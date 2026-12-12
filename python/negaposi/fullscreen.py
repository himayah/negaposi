"""フルスクリーン表示画面。"""
import tkinter as tk
from pathlib import Path
from tkinter import messagebox

from PIL import Image, ImageTk

from . import image_ops
from .dialogs import ask_yes_no
from .file_io import save_image
from .model import ImageEditSession

_BUTTONS = (
    ("色反転", image_ops.invert),
    ("白黒化", image_ops.grayscale),
    ("右回転", image_ops.rotate_right),
    ("左回転", image_ops.rotate_left),
    ("左右反転", image_ops.mirror),
)


class FullscreenViewer(tk.Toplevel):
    """1枚の画像をフルスクリーンで表示し、加工・アンドゥ・保存を行う画面。"""

    def __init__(self, master: tk.Widget, path: Path, image: Image.Image):
        super().__init__(master)
        self.path = path
        self.session = ImageEditSession(image)
        self._photo: ImageTk.PhotoImage | None = None

        self.configure(bg="black")
        self.attributes("-fullscreen", True)
        self.bind("<Escape>", self._on_escape)
        self.protocol("WM_DELETE_WINDOW", self._on_escape)

        self.image_label = tk.Label(self, bg="black")
        self.image_label.pack(fill=tk.BOTH, expand=True)
        self.image_label.bind("<Configure>", lambda e: self._redraw())

        button_frame = tk.Frame(self, bg="black")
        button_frame.place(relx=1.0, rely=1.0, anchor="se", x=-20, y=-20)
        for label, op in _BUTTONS:
            tk.Button(button_frame, text=label, width=10,
                      command=lambda op=op: self._apply(op)).pack(pady=2)
        self.undo_button = tk.Button(button_frame, text="戻す", width=10,
                                      command=self._undo, state=tk.DISABLED)
        self.undo_button.pack(pady=2)
        tk.Button(button_frame, text="保存", width=10, command=self._save).pack(pady=2)

        self.after(10, self._redraw)

    def _apply(self, op) -> None:
        self.session.apply(op)
        self._update_undo_button()
        self._redraw()

    def _undo(self) -> None:
        self.session.undo()
        self._update_undo_button()
        self._redraw()

    def _update_undo_button(self) -> None:
        self.undo_button.configure(state=tk.NORMAL if self.session.can_undo() else tk.DISABLED)

    def _redraw(self) -> None:
        width = self.image_label.winfo_width() or self.winfo_screenwidth()
        height = self.image_label.winfo_height() or self.winfo_screenheight()
        shown = self.session.current.copy()
        shown.thumbnail((max(width, 1), max(height, 1)))
        self._photo = ImageTk.PhotoImage(shown, master=self)
        self.image_label.configure(image=self._photo)

    def _save(self) -> None:
        if not self.session.has_changes:
            if not ask_yes_no(self, "保存確認", "加工していません。同じ内容で保存しますか?",
                               "保存する", "保存しない"):
                return
        try:
            out_path = save_image(self.session.current, self.path)
        except OSError as exc:
            messagebox.showerror("保存エラー", f"保存に失敗しました:\n{exc}")
            return
        self.session.mark_saved()
        messagebox.showinfo("保存完了", f"保存しました:\n{out_path}")

    def _on_escape(self, event=None) -> None:
        if self.session.unsaved_changes:
            discard = ask_yes_no(
                self, "確認",
                "加工内容は保存されていません。閉じると破棄されます。よろしいですか?",
                "閉じる(破棄)", "キャンセル",
            )
            if not discard:
                return
        self.destroy()
