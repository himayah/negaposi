"""ファイラー兼サムネイル一覧画面。"""
import tkinter as tk
from pathlib import Path
from tkinter import filedialog, messagebox

from PIL import Image, ImageTk

from . import image_ops
from .dialogs import ask_yes_no
from .file_io import save_image
from .fullscreen import FullscreenViewer
from .model import BatchEditSession

THUMB_SIZE = 200
GRID_PADDING = 10
BG_COLOR = "#dddddd"

_TOOLBAR_BUTTONS = (
    ("色反転", image_ops.invert),
    ("白黒化", image_ops.grayscale),
    ("右回転", image_ops.rotate_right),
    ("左回転", image_ops.rotate_left),
    ("左右反転", image_ops.mirror),
)


class ThumbnailApp:
    """サムネイル一覧画面。フォルダ内画像の表示・一括加工・保存を行う。"""

    def __init__(self, root: tk.Tk):
        self.root = root
        self.root.title("フィルムスキャン画像管理")
        self.root.geometry("1200x800")

        self.folder: Path | None = None
        self.image_paths: list[Path] = []
        self.batch: BatchEditSession | None = None
        self.thumb_cache: dict[Path, ImageTk.PhotoImage] = {}
        self._columns = 1
        self.status_var = tk.StringVar(value="フォルダを開いてください")

        self._build_toolbar()
        self._build_grid_area()
        self._build_statusbar()

        self.root.protocol("WM_DELETE_WINDOW", self._on_exit_request)
        self.root.after(100, self.open_folder)

    # --- UI構築 -----------------------------------------------------

    def _build_toolbar(self) -> None:
        bar = tk.Frame(self.root)
        bar.pack(side=tk.TOP, fill=tk.X)

        tk.Button(bar, text="フォルダを開く", command=self.open_folder).pack(
            side=tk.LEFT, padx=2, pady=4)
        tk.Frame(bar, width=1, bg="gray", height=24).pack(side=tk.LEFT, padx=6)

        for label, op in _TOOLBAR_BUTTONS:
            tk.Button(bar, text=label, command=lambda op=op: self.apply_batch_op(op)).pack(
                side=tk.LEFT, padx=2, pady=4)

        self.undo_button = tk.Button(bar, text="戻す", command=self.undo_batch, state=tk.DISABLED)
        self.undo_button.pack(side=tk.LEFT, padx=2, pady=4)
        tk.Button(bar, text="保存", command=self.save_batch).pack(side=tk.LEFT, padx=2, pady=4)

    def _build_grid_area(self) -> None:
        container = tk.Frame(self.root)
        container.pack(side=tk.TOP, fill=tk.BOTH, expand=True)

        self.canvas = tk.Canvas(container, bg=BG_COLOR, highlightthickness=0)
        vbar = tk.Scrollbar(container, orient=tk.VERTICAL, command=self.canvas.yview)
        self.canvas.configure(yscrollcommand=vbar.set)
        vbar.pack(side=tk.RIGHT, fill=tk.Y)
        self.canvas.pack(side=tk.LEFT, fill=tk.BOTH, expand=True)

        self.grid_frame = tk.Frame(self.canvas, bg=BG_COLOR)
        self.canvas.create_window((0, 0), window=self.grid_frame, anchor="nw")
        self.grid_frame.bind(
            "<Configure>",
            lambda e: self.canvas.configure(scrollregion=self.canvas.bbox("all")),
        )
        self.canvas.bind("<Configure>", self._on_canvas_resize)

    def _build_statusbar(self) -> None:
        tk.Label(self.root, textvariable=self.status_var, anchor="w").pack(
            side=tk.BOTTOM, fill=tk.X)

    # --- フォルダ読み込み ---------------------------------------------

    def open_folder(self) -> None:
        folder = filedialog.askdirectory(title="画像フォルダを選択")
        if not folder:
            if self.folder is None:
                # 初回起動時はダイアログを再表示する
                self.root.after(100, self.open_folder)
            return
        self._load_folder(Path(folder))

    def _load_folder(self, folder: Path) -> None:
        self.folder = folder
        candidates = sorted(
            p for p in folder.iterdir()
            if p.is_file() and p.suffix.lower() in image_ops.SUPPORTED_EXTENSIONS
        )

        images: dict[Path, Image.Image] = {}
        failed = 0
        for path in candidates:
            try:
                img = Image.open(path)
            except OSError:
                failed += 1
                continue
            try:
                img.load()
            except OSError:
                img.close()
                failed += 1
                continue
            images[path] = img

        self.image_paths = [p for p in candidates if p in images]
        self.batch = BatchEditSession(images)
        self.thumb_cache.clear()
        self._update_undo_button()
        self._render_grid()

        message = f"{folder} ({len(self.image_paths)}枚)"
        if failed:
            message += f" / 読み込み失敗 {failed}件"
        self.status_var.set(message)

    # --- サムネイル表示 -----------------------------------------------

    def _on_canvas_resize(self, event: tk.Event) -> None:
        columns = max(1, event.width // (THUMB_SIZE + GRID_PADDING * 2))
        if columns != self._columns:
            self._columns = columns
            self._render_grid()

    def _get_thumbnail(self, path: Path) -> ImageTk.PhotoImage:
        cached = self.thumb_cache.get(path)
        if cached is not None:
            return cached
        shown = self.batch.images[path].copy()
        shown.thumbnail((THUMB_SIZE, THUMB_SIZE))
        photo = ImageTk.PhotoImage(shown, master=self.root)
        self.thumb_cache[path] = photo
        return photo

    def _render_grid(self) -> None:
        for child in self.grid_frame.winfo_children():
            child.destroy()
        if self.batch is None:
            return
        for index, path in enumerate(self.image_paths):
            photo = self._get_thumbnail(path)
            cell = tk.Frame(self.grid_frame, width=THUMB_SIZE, height=THUMB_SIZE, bg=BG_COLOR)
            cell.pack_propagate(False)  # 画像のアスペクト比に関わらずセルを200x200に固定する
            cell.grid(row=index // self._columns, column=index % self._columns,
                       padx=GRID_PADDING, pady=GRID_PADDING)
            label = tk.Label(cell, image=photo, bg=BG_COLOR)
            label.pack(expand=True)
            label.bind("<Button-1>", lambda e, p=path: self.open_fullscreen(p))

    # --- フルスクリーン -----------------------------------------------

    def open_fullscreen(self, path: Path) -> None:
        # サムネイル一覧から1枚を選んでフルスクリーンに入ると、一括アンドゥ履歴をリセットする。
        self.batch.reset_history()
        self._update_undo_button()
        FullscreenViewer(self.root, path, self.batch.images[path])

    # --- 一括処理 -----------------------------------------------------

    def apply_batch_op(self, op) -> None:
        if not self.batch or not self.image_paths:
            return
        self.batch.apply(op)
        self.thumb_cache.clear()
        self._update_undo_button()
        self._render_grid()

    def undo_batch(self) -> None:
        if not self.batch:
            return
        self.batch.undo()
        self.thumb_cache.clear()
        self._update_undo_button()
        self._render_grid()

    def _update_undo_button(self) -> None:
        enabled = bool(self.batch and self.batch.can_undo())
        self.undo_button.configure(state=tk.NORMAL if enabled else tk.DISABLED)

    def save_batch(self) -> None:
        if not self.batch or not self.image_paths:
            return
        if not self.batch.has_changes:
            if not ask_yes_no(self.root, "保存確認", "加工していません。同じ内容で保存しますか?",
                               "保存する", "保存しない"):
                return

        saved = 0
        for path in self.image_paths:
            try:
                save_image(self.batch.images[path], path)
                saved += 1
            except OSError as exc:
                messagebox.showerror(
                    "保存エラー",
                    f"{path.name} の保存に失敗したため、保存を中止しました({saved}枚保存済み)。\n\n{exc}",
                )
                self.status_var.set(f"保存を中止しました({saved}枚保存済み、{self.folder})")
                return

        self.batch.mark_saved()
        self.status_var.set(f"{saved}枚を保存しました({self.folder})")

    # --- アプリ終了 -----------------------------------------------------

    def _on_exit_request(self) -> None:
        if self.batch and self.batch.unsaved_changes:
            discard = ask_yes_no(
                self.root, "確認",
                "加工内容は保存されていません。終了すると破棄されます。よろしいですか?",
                "終了する(破棄)", "キャンセル",
            )
            if not discard:
                return
        self.root.destroy()
