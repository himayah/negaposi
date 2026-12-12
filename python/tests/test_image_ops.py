from PIL import Image

from negaposi import image_ops


def test_is_color():
    assert image_ops.is_color(Image.new("RGB", (2, 2)))
    assert image_ops.is_color(Image.new("RGBA", (2, 2)))
    assert not image_ops.is_color(Image.new("L", (2, 2)))
    assert not image_ops.is_color(Image.new("1", (2, 2)))
    assert not image_ops.is_color(Image.new("LA", (2, 2)))


def test_invert_rgb():
    img = Image.new("RGB", (2, 2), (10, 20, 30))
    result = image_ops.invert(img)
    assert result.getpixel((0, 0)) == (245, 235, 225)


def test_invert_l():
    img = Image.new("L", (2, 2), 100)
    result = image_ops.invert(img)
    assert result.mode == "L"
    assert result.getpixel((0, 0)) == 155


def test_invert_rgba_preserves_alpha():
    img = Image.new("RGBA", (2, 2), (10, 20, 30, 77))
    result = image_ops.invert(img)
    assert result.mode == "RGBA"
    assert result.getpixel((0, 0)) == (245, 235, 225, 77)


def test_invert_la_preserves_alpha():
    img = Image.new("LA", (2, 2), (100, 50))
    result = image_ops.invert(img)
    assert result.mode == "LA"
    assert result.getpixel((0, 0)) == (155, 50)


def test_invert_1bit_mode_keeps_mode():
    img = Image.new("1", (2, 2), 0)
    result = image_ops.invert(img)
    assert result.mode == "1"
    assert not image_ops.is_color(result)


def test_grayscale_noop_for_mono():
    assert image_ops.grayscale(Image.new("L", (2, 2))) is None
    assert image_ops.grayscale(Image.new("1", (2, 2))) is None


def test_grayscale_converts_color():
    img = Image.new("RGB", (2, 2), (10, 200, 50))
    result = image_ops.grayscale(img)
    assert result is not None
    r, g, b = result.getpixel((0, 0))
    assert r == g == b


def test_grayscale_preserves_alpha():
    img = Image.new("RGBA", (2, 2), (10, 200, 50, 42))
    result = image_ops.grayscale(img)
    assert result.mode == "RGBA"
    assert result.getpixel((0, 0))[3] == 42


def test_rotate_right_swaps_dimensions():
    img = Image.new("RGB", (10, 20))
    assert image_ops.rotate_right(img).size == (20, 10)


def test_rotate_left_swaps_dimensions():
    img = Image.new("RGB", (10, 20))
    assert image_ops.rotate_left(img).size == (20, 10)


def _corner_marked_image():
    img = Image.new("RGB", (2, 2))
    img.putpixel((0, 0), (255, 0, 0))      # 左上
    img.putpixel((1, 0), (0, 255, 0))      # 右上
    img.putpixel((0, 1), (0, 0, 255))      # 左下
    img.putpixel((1, 1), (255, 255, 255))  # 右下
    return img


def test_rotate_right_is_clockwise():
    result = image_ops.rotate_right(_corner_marked_image())
    assert result.getpixel((0, 0)) == (0, 0, 255)      # 元の左下が左上に来る
    assert result.getpixel((1, 0)) == (255, 0, 0)
    assert result.getpixel((0, 1)) == (255, 255, 255)
    assert result.getpixel((1, 1)) == (0, 255, 0)


def test_rotate_left_is_counter_clockwise():
    result = image_ops.rotate_left(_corner_marked_image())
    assert result.getpixel((0, 0)) == (0, 255, 0)      # 元の右上が左上に来る
    assert result.getpixel((1, 0)) == (255, 255, 255)
    assert result.getpixel((0, 1)) == (255, 0, 0)
    assert result.getpixel((1, 1)) == (0, 0, 255)


def test_mirror_flips_horizontally():
    img = Image.new("RGB", (2, 1))
    img.putpixel((0, 0), (255, 0, 0))
    img.putpixel((1, 0), (0, 255, 0))
    result = image_ops.mirror(img)
    assert result.getpixel((0, 0)) == (0, 255, 0)
    assert result.getpixel((1, 0)) == (255, 0, 0)
