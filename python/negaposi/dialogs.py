"""仕様で指定されたボタン文言を持つ確認ダイアログ。"""
import tkinter as tk


def ask_yes_no(parent: tk.Widget, title: str, message: str, yes_label: str, no_label: str) -> bool:
    """yes_label/no_label のボタンを持つ確認ダイアログを表示し、yes側が押されたかを返す。"""
    result = {"value": False}

    dialog = tk.Toplevel(parent)
    dialog.title(title)
    dialog.resizable(False, False)
    dialog.transient(parent)

    tk.Label(dialog, text=message, justify=tk.LEFT, padx=24, pady=16).pack()

    button_frame = tk.Frame(dialog)
    button_frame.pack(pady=(0, 16))

    def on_yes() -> None:
        result["value"] = True
        dialog.destroy()

    def on_no() -> None:
        result["value"] = False
        dialog.destroy()

    tk.Button(button_frame, text=yes_label, width=14, command=on_yes).pack(side=tk.LEFT, padx=8)
    tk.Button(button_frame, text=no_label, width=14, command=on_no).pack(side=tk.LEFT, padx=8)
    dialog.protocol("WM_DELETE_WINDOW", on_no)

    dialog.update_idletasks()
    px = parent.winfo_rootx() + (parent.winfo_width() - dialog.winfo_width()) // 2
    py = parent.winfo_rooty() + (parent.winfo_height() - dialog.winfo_height()) // 2
    dialog.geometry(f"+{max(px, 0)}+{max(py, 0)}")

    dialog.grab_set()
    dialog.wait_window()
    return result["value"]
