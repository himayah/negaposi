"""加工済み画像の保存処理。"""
from pathlib import Path

from PIL import Image

PROCESSED_DIR_NAME = "加工済み"


def resolve_output_path(original_path: Path) -> Path:
    """保存先パスを決定する。同名ファイルが存在する場合は連番を付けて衝突を避ける。"""
    out_dir = original_path.parent / PROCESSED_DIR_NAME
    out_dir.mkdir(exist_ok=True)
    stem, suffix = original_path.stem, original_path.suffix
    candidate = out_dir / f"{stem}_r{suffix}"
    n = 2
    while candidate.exists():
        candidate = out_dir / f"{stem}_r({n}){suffix}"
        n += 1
    return candidate


def save_image(image: Image.Image, original_path: Path) -> Path:
    """元画像と同じ形式で、加工済みフォルダに保存する。"""
    out_path = resolve_output_path(original_path)
    to_save = image
    if out_path.suffix.lower() in (".jpg", ".jpeg") and image.mode not in ("RGB", "L"):
        to_save = image.convert("RGB")
    to_save.save(out_path)
    return out_path
