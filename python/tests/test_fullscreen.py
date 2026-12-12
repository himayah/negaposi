import tkinter as tk
from pathlib import Path

import pytest
from PIL import Image

from negaposi import image_ops
from negaposi.fullscreen import FullscreenViewer


def _unexpected_call(*args, **kwargs):
    raise AssertionError("呼ばれないはずの確認ダイアログが呼ばれた")


@pytest.fixture(scope="module")
def shared_root():
    # テストごとに tk.Tk() を作り直すとTclインタープリタの初期化が不安定になるため、
    # モジュール内で1つのルートウィンドウを共有する。
    r = tk.Tk()
    r.withdraw()
    yield r
    r.destroy()


@pytest.fixture
def root(shared_root):
    yield shared_root
    for child in shared_root.winfo_children():
        child.destroy()


def test_apply_and_undo_updates_button_state(root):
    img = Image.new("RGB", (4, 4), (1, 2, 3))
    viewer = FullscreenViewer(root, Path("dummy.jpg"), img)
    viewer.withdraw()

    assert str(viewer.undo_button["state"]) == "disabled"

    viewer._apply(image_ops.invert)
    assert str(viewer.undo_button["state"]) == "normal"
    assert viewer.session.unsaved_changes

    viewer._undo()
    assert str(viewer.undo_button["state"]) == "disabled"
    assert not viewer.session.unsaved_changes


def test_escape_without_changes_closes_immediately(root, monkeypatch):
    img = Image.new("RGB", (4, 4), (1, 2, 3))
    viewer = FullscreenViewer(root, Path("dummy.jpg"), img)
    viewer.withdraw()

    monkeypatch.setattr("negaposi.fullscreen.ask_yes_no", _unexpected_call)
    viewer._on_escape()

    assert not viewer.winfo_exists()


def test_escape_with_unsaved_changes_prompts_and_can_cancel(root, monkeypatch):
    img = Image.new("RGB", (4, 4), (1, 2, 3))
    viewer = FullscreenViewer(root, Path("dummy.jpg"), img)
    viewer.withdraw()
    viewer._apply(image_ops.invert)

    monkeypatch.setattr("negaposi.fullscreen.ask_yes_no", lambda *a, **k: False)
    viewer._on_escape()
    assert viewer.winfo_exists()  # キャンセルしたので閉じない

    monkeypatch.setattr("negaposi.fullscreen.ask_yes_no", lambda *a, **k: True)
    viewer._on_escape()
    assert not viewer.winfo_exists()


def test_save_then_escape_without_prompt(root, tmp_path, monkeypatch):
    src = tmp_path / "photo.jpg"
    img = Image.new("RGB", (4, 4), (1, 2, 3))
    img.save(src)

    viewer = FullscreenViewer(root, src, img)
    viewer.withdraw()
    viewer._apply(image_ops.invert)

    monkeypatch.setattr("negaposi.fullscreen.messagebox.showinfo", lambda *a, **k: None)
    viewer._save()
    assert (tmp_path / "加工済み" / "photo_r.jpg").exists()
    assert not viewer.session.unsaved_changes

    monkeypatch.setattr("negaposi.fullscreen.ask_yes_no", _unexpected_call)
    viewer._on_escape()
    assert not viewer.winfo_exists()
