"""フィルムスキャン画像管理アプリ(Python試作版)のエントリポイント。"""
import tkinter as tk

from negaposi.app import ThumbnailApp


def main() -> None:
    root = tk.Tk()
    ThumbnailApp(root)
    root.mainloop()


if __name__ == "__main__":
    main()
