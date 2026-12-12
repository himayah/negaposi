import tkinter as tk

import pytest
from PIL import Image

from negaposi import image_ops
from negaposi.app import ThumbnailApp


def _unexpected_call(*args, **kwargs):
    raise AssertionError("呼ばれないはずの処理が呼ばれた")


@pytest.fixture(scope="module")
def shared_root():
    # テストごとに tk.Tk() を作り直すとTclインタープリタの初期化が不安定になるため、
    # モジュール内で1つのルートウィンドウを共有する。
    root = tk.Tk()
    root.withdraw()
    yield root
    root.destroy()


@pytest.fixture
def app(monkeypatch, shared_root):
    # 起動時のフォルダ選択ダイアログは各テストで明示的に _load_folder を呼ぶため無効化する。
    monkeypatch.setattr("negaposi.app.filedialog.askdirectory", lambda **kwargs: "")
    instance = ThumbnailApp(shared_root)
    yield instance
    for child in shared_root.winfo_children():
        child.destroy()


def make_folder(tmp_path, filenames):
    for name in filenames:
        Image.new("RGB", (4, 4), (10, 20, 30)).save(tmp_path / name)
    return tmp_path


def test_load_folder_filters_supported_extensions(app, tmp_path):
    make_folder(tmp_path, ["a.jpg", "b.png"])
    (tmp_path / "note.txt").write_text("not an image")

    app._load_folder(tmp_path)

    assert len(app.image_paths) == 2
    assert {p.suffix for p in app.image_paths} == {".jpg", ".png"}


def test_load_folder_skips_corrupt_image(app, tmp_path):
    make_folder(tmp_path, ["a.jpg"])
    (tmp_path / "broken.png").write_bytes(b"not a real png")

    app._load_folder(tmp_path)

    assert len(app.image_paths) == 1
    assert "読み込み失敗" in app.status_var.get()


def test_apply_batch_op_updates_undo_button(app, tmp_path):
    make_folder(tmp_path, ["a.jpg"])
    app._load_folder(tmp_path)

    assert str(app.undo_button["state"]) == "disabled"
    app.apply_batch_op(image_ops.invert)
    assert str(app.undo_button["state"]) == "normal"

    app.undo_batch()
    assert str(app.undo_button["state"]) == "disabled"


def test_open_fullscreen_resets_batch_history_but_keeps_images(app, tmp_path, monkeypatch):
    make_folder(tmp_path, ["a.jpg"])
    app._load_folder(tmp_path)
    app.apply_batch_op(image_ops.invert)
    assert app.batch.can_undo()
    path = app.image_paths[0]
    expected_image = app.batch.images[path]

    monkeypatch.setattr("negaposi.app.FullscreenViewer", lambda *a, **k: None)
    app.open_fullscreen(path)

    assert not app.batch.can_undo()
    assert app.batch.images[path] is expected_image


def test_save_batch_prompts_when_no_changes(app, tmp_path, monkeypatch):
    make_folder(tmp_path, ["a.jpg"])
    app._load_folder(tmp_path)

    calls = []
    monkeypatch.setattr("negaposi.app.ask_yes_no", lambda *a, **k: calls.append(1) or False)
    app.save_batch()

    assert calls == [1]
    assert not (tmp_path / "加工済み").exists()


def test_save_batch_saves_without_prompt_when_changed(app, tmp_path, monkeypatch):
    make_folder(tmp_path, ["a.jpg"])
    app._load_folder(tmp_path)
    app.apply_batch_op(image_ops.invert)

    monkeypatch.setattr("negaposi.app.ask_yes_no", _unexpected_call)
    app.save_batch()

    assert (tmp_path / "加工済み" / "a_r.jpg").exists()
    assert not app.batch.unsaved_changes


def test_save_batch_aborts_on_first_error(app, tmp_path, monkeypatch):
    make_folder(tmp_path, ["a.jpg", "b.jpg"])
    app._load_folder(tmp_path)
    app.apply_batch_op(image_ops.invert)

    def fake_save(image, path):
        if path.name == "a.jpg":
            raise OSError("permission denied")
        raise AssertionError("1件目で中止すべきなのに2件目が呼ばれた")

    monkeypatch.setattr("negaposi.app.save_image", fake_save)
    monkeypatch.setattr("negaposi.app.messagebox.showerror", lambda *a, **k: None)
    app.save_batch()

    assert "中止" in app.status_var.get()


def test_exit_request_prompts_and_can_cancel(app, tmp_path, monkeypatch):
    make_folder(tmp_path, ["a.jpg"])
    app._load_folder(tmp_path)
    app.apply_batch_op(image_ops.invert)

    monkeypatch.setattr("negaposi.app.ask_yes_no", lambda *a, **k: False)
    destroyed = []
    monkeypatch.setattr(app.root, "destroy", lambda: destroyed.append(1))

    app._on_exit_request()

    assert destroyed == []


def test_exit_request_closes_without_prompt_when_no_unsaved_changes(app, tmp_path, monkeypatch):
    make_folder(tmp_path, ["a.jpg"])
    app._load_folder(tmp_path)

    monkeypatch.setattr("negaposi.app.ask_yes_no", _unexpected_call)
    destroyed = []
    monkeypatch.setattr(app.root, "destroy", lambda: destroyed.append(1))

    app._on_exit_request()

    assert destroyed == [1]
