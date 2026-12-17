# -*- coding: utf-8 -*-
"""按 hwnd 驱动 di-codex：前台化 + 点击 + 截图。hwnd 由命令行传入，避免标题匹配乱码。"""
import argparse
import ctypes
import ctypes.wintypes as w
import time

from _cap import capture, rect

user32 = ctypes.windll.user32
SW_RESTORE = 9
MDOWN, MUP = 0x0002, 0x0004


def bring(hwnd):
    if user32.IsIconic(hwnd):
        user32.ShowWindow(hwnd, SW_RESTORE)
    user32.BringWindowToTop(hwnd)
    user32.SetForegroundWindow(hwnd)
    for _ in range(25):
        if user32.GetForegroundWindow() == hwnd:
            return True
        time.sleep(0.1)
    return user32.GetForegroundWindow() == hwnd


def click(hwnd, x, y):
    lx, ly, _, _ = rect(hwnd)
    user32.SetCursorPos(int(lx + x), int(ly + y))
    time.sleep(0.15)
    user32.mouse_event(MDOWN, 0, 0, 0, 0)
    time.sleep(0.10)
    user32.mouse_event(MUP, 0, 0, 0, 0)
    time.sleep(0.9)


if __name__ == "__main__":
    ap = argparse.ArgumentParser()
    ap.add_argument("--hwnd", type=int, required=True)
    ap.add_argument("--click", action="append", default=[])
    ap.add_argument("--shot", default=None)
    a = ap.parse_args()
    hwnd = a.hwnd
    print("rect", rect(hwnd), "fg_ok", bring(hwnd))
    for c in a.click:
        x, y = (int(v) for v in c.split(","))
        click(hwnd, x, y)
        print("clicked", x, y)
    if a.shot:
        print("saved", capture(hwnd, a.shot))
