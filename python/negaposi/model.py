"""編集状態(アンドゥ履歴)の管理。

フルスクリーン表示での単一画像の編集(ImageEditSession)と、サムネイル一覧での
フォルダ全体への一括編集(BatchEditSession)は、それぞれ独立した履歴を持つ。
"""
from PIL import Image


class ImageEditSession:
    """フルスクリーン表示で1枚の画像を編集する際のアンドゥ履歴を管理する。"""

    def __init__(self, image: Image.Image):
        self.current = image
        self._undo_stack: list[Image.Image] = []
        self._saved_image = image  # 直前に保存した時点のImageオブジェクト(未加工ならopen直後の画像)

    @property
    def has_changes(self) -> bool:
        """一度でも加工しているか(アンドゥ履歴があるか)。保存ずみかどうかは問わない。"""
        return bool(self._undo_stack)

    @property
    def unsaved_changes(self) -> bool:
        """現在の表示内容が、直前に保存した内容と異なるか。

        image_ops の各関数は加工のたびに新しい Image オブジェクトを返す(元のオブジェクトを
        書き換えない)ため、「保存時点のオブジェクトと同一かどうか」で未保存判定ができる。
        これにより、保存後にアンドゥで保存時点の状態まで戻った場合は自動的に未保存扱いが解除される。
        """
        return self.current is not self._saved_image

    def can_undo(self) -> bool:
        return bool(self._undo_stack)

    def apply(self, op) -> None:
        result = op(self.current)
        if result is None:
            return
        self._undo_stack.append(self.current)
        self.current = result

    def undo(self) -> None:
        if self._undo_stack:
            self.current = self._undo_stack.pop()

    def mark_saved(self) -> None:
        """保存操作の直後に呼ぶ。アンドゥ履歴は保持したまま、保存時点を現在の状態に更新する。"""
        self._saved_image = self.current


class BatchEditSession:
    """サムネイル一覧でのフォルダ全体への一括編集のアンドゥ履歴を管理する。"""

    def __init__(self, images: dict):
        self.images: dict = dict(images)
        self._undo_stack: list[dict] = []
        self._saved_images: dict = dict(images)  # 直前に保存した時点の各画像オブジェクト

    @property
    def has_changes(self) -> bool:
        return bool(self._undo_stack)

    @property
    def unsaved_changes(self) -> bool:
        """現在の各画像が、直前に保存した内容と異なるか(アプリ終了時の確認に使う)。"""
        if self.images.keys() != self._saved_images.keys():
            return True
        return any(image is not self._saved_images[path] for path, image in self.images.items())

    def can_undo(self) -> bool:
        return bool(self._undo_stack)

    def apply(self, op) -> None:
        new_images = {}
        changed = False
        for path, image in self.images.items():
            result = op(image)
            if result is None:
                new_images[path] = image
            else:
                new_images[path] = result
                changed = True
        if changed:
            self._undo_stack.append(dict(self.images))
            self.images = new_images

    def undo(self) -> None:
        if self._undo_stack:
            self.images = self._undo_stack.pop()

    def reset_history(self) -> None:
        """アンドゥ可能な段数のみを破棄する(現在の画像の状態は変更しない)。"""
        self._undo_stack.clear()

    def mark_saved(self) -> None:
        """保存操作の直後に呼ぶ。保存時点を現在の状態に更新する。"""
        self._saved_images = dict(self.images)
