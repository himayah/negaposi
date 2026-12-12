"""画像加工処理。カラー画像とモノクロ画像でそれぞれ適した処理を行う。

各関数は加工後の新しい Image を返す。処理の意味がない場合(例: モノクロ画像への
白黒化)は None を返し、呼び出し側はこれを「無加工」として扱う(アンドゥ履歴に積まない)。
"""
from PIL import Image, ImageOps

SUPPORTED_EXTENSIONS = {".jpg", ".jpeg", ".png", ".tif", ".tiff", ".bmp"}

_MONO_MODES = {"L", "1", "LA"}


def is_color(image: Image.Image) -> bool:
    return image.mode not in _MONO_MODES


def invert(image: Image.Image) -> Image.Image:
    """ネガポジ反転(255-値)。アルファチャンネルがあれば保持する。"""
    if image.mode == "RGBA":
        alpha = image.getchannel("A")
        inverted = ImageOps.invert(image.convert("RGB"))
        inverted.putalpha(alpha)
        return inverted
    if image.mode == "LA":
        alpha = image.getchannel("A")
        inverted = ImageOps.invert(image.convert("L"))
        inverted.putalpha(alpha)
        return inverted
    if image.mode in ("RGB", "L"):
        return ImageOps.invert(image)
    if image.mode == "1":
        # "1" はモノクロ系として扱うため、反転後もモードを "1" のまま保つ。
        return ImageOps.invert(image.convert("L")).convert("1")
    return ImageOps.invert(image.convert("RGB"))


def grayscale(image: Image.Image):
    """白黒化。元がモノクロ画像の場合は何もしない(None を返す)。"""
    if not is_color(image):
        return None
    if image.mode == "RGBA":
        alpha = image.getchannel("A")
        gray = image.convert("L").convert("RGB")
        gray.putalpha(alpha)
        return gray
    return image.convert("RGB").convert("L").convert("RGB")


def rotate_right(image: Image.Image) -> Image.Image:
    """時計回りに90度回転する。"""
    return image.rotate(-90, expand=True)


def rotate_left(image: Image.Image) -> Image.Image:
    """反時計回りに90度回転する。"""
    return image.rotate(90, expand=True)


def mirror(image: Image.Image) -> Image.Image:
    """左右反転する。"""
    return ImageOps.mirror(image)
