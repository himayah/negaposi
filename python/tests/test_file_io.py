from PIL import Image

from negaposi import file_io


def test_resolve_output_path_creates_processed_dir(tmp_path):
    src = tmp_path / "photo.jpg"
    out = file_io.resolve_output_path(src)
    assert out.parent.name == file_io.PROCESSED_DIR_NAME
    assert out.parent.is_dir()
    assert out.name == "photo_r.jpg"


def test_resolve_output_path_avoids_collision(tmp_path):
    src = tmp_path / "photo.jpg"
    processed = tmp_path / file_io.PROCESSED_DIR_NAME
    processed.mkdir()
    (processed / "photo_r.jpg").touch()
    (processed / "photo_r(2).jpg").touch()

    out = file_io.resolve_output_path(src)
    assert out.name == "photo_r(3).jpg"


def test_save_image_same_format_as_original(tmp_path):
    src = tmp_path / "photo.png"
    img = Image.new("RGB", (4, 4), (10, 20, 30))
    img.save(src)

    out_path = file_io.save_image(img, src)
    assert out_path.suffix == ".png"
    with Image.open(out_path) as reopened:
        assert reopened.format == "PNG"


def test_save_image_converts_rgba_for_jpeg(tmp_path):
    src = tmp_path / "photo.jpg"
    img = Image.new("RGB", (4, 4), (10, 20, 30))
    img.save(src)

    rgba = Image.new("RGBA", (4, 4), (10, 20, 30, 128))
    out_path = file_io.save_image(rgba, src)
    with Image.open(out_path) as reopened:
        assert reopened.mode == "RGB"


def test_save_image_sequential_naming_on_repeat_save(tmp_path):
    src = tmp_path / "photo.bmp"
    img = Image.new("RGB", (2, 2), (1, 2, 3))
    img.save(src)

    out1 = file_io.save_image(img, src)
    out2 = file_io.save_image(img, src)
    assert out1.name == "photo_r.bmp"
    assert out2.name == "photo_r(2).bmp"
