from PIL import Image

from negaposi import image_ops, model


def test_image_edit_session_apply_and_undo():
    img = Image.new("RGB", (2, 2), (1, 2, 3))
    session = model.ImageEditSession(img)
    assert not session.can_undo()
    assert not session.has_changes
    assert not session.unsaved_changes

    session.apply(image_ops.invert)
    assert session.can_undo()
    assert session.has_changes
    assert session.unsaved_changes

    session.undo()
    assert not session.can_undo()
    assert session.current is img


def test_image_edit_session_noop_does_not_push_history():
    mono = Image.new("L", (2, 2), 50)
    session = model.ImageEditSession(mono)
    session.apply(image_ops.grayscale)  # 既にモノクロなので無加工
    assert not session.can_undo()
    assert not session.unsaved_changes


def test_image_edit_session_mark_saved_then_undo_to_saved_point():
    img = Image.new("RGB", (2, 2), (1, 2, 3))
    session = model.ImageEditSession(img)
    session.apply(image_ops.invert)
    session.mark_saved()
    assert not session.unsaved_changes
    assert session.can_undo()  # 保存後も保存前まで戻せる

    session.apply(image_ops.mirror)
    assert session.unsaved_changes

    session.undo()
    assert not session.unsaved_changes  # 保存時点の状態に戻った

    session.undo()
    assert session.unsaved_changes  # 保存時点より前まで戻った


def test_batch_edit_session_mixed_mono_and_color():
    mono = Image.new("L", (2, 2), 10)
    color = Image.new("RGB", (2, 2), (1, 2, 3))
    batch = model.BatchEditSession({"mono": mono, "color": color})

    batch.apply(image_ops.grayscale)  # monoは無加工、colorは変化
    assert batch.can_undo()  # 全体としては変化があったので履歴に積まれる
    assert batch.images["mono"] is mono
    assert batch.images["color"] is not color


def test_batch_edit_session_all_noop_does_not_push_history():
    mono_a = Image.new("L", (2, 2), 10)
    mono_b = Image.new("1", (2, 2), 0)
    batch = model.BatchEditSession({"a": mono_a, "b": mono_b})
    batch.apply(image_ops.grayscale)
    assert not batch.can_undo()


def test_batch_edit_session_reset_history_keeps_images():
    color = Image.new("RGB", (2, 2), (1, 2, 3))
    batch = model.BatchEditSession({"x": color})
    batch.apply(image_ops.invert)
    changed = batch.images["x"]

    batch.reset_history()

    assert not batch.can_undo()
    assert batch.images["x"] is changed  # 既に適用した加工結果は保持される


def test_batch_edit_session_unsaved_changes_and_mark_saved():
    color = Image.new("RGB", (2, 2), (1, 2, 3))
    batch = model.BatchEditSession({"x": color})
    assert not batch.unsaved_changes

    batch.apply(image_ops.invert)
    assert batch.unsaved_changes

    batch.mark_saved()
    assert not batch.unsaved_changes

    batch.undo()
    assert batch.unsaved_changes
