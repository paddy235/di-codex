# -*- coding: utf-8 -*-
"""Launch di-codex with boot filters, park the cursor outside the window, screenshot.

`shot_app.py` grabs straight after launch, so whenever the real cursor happens to
sit over the app the grab catches a hover tooltip. This variant moves the pointer
out of the window rect and lets egui process the leave event before grabbing.

Usage:
    python tools/shot_clean.py --out docs/x.png -- --cat=set
"""
import argparse
import ctypes
import os
import struct
import subprocess
import sys
import time

EXE = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))),
                   "dist", "di-codex.exe")
TITLE = "暗黑不朽图鉴"
HERE = os.path.dirname(os.path.abspath(__file__))
# 抓图复用 di-re 里的 shot_win（PrintWindow 抓窗口，不受遮挡影响）
sys.path.insert(0, HERE)
sys.path.insert(0, r"D:\work\ai\deepseek\workspace\游戏\di-re\tools")


def find_window(timeout=30.0):
    u = ctypes.windll.user32
    t0 = time.time()
    while time.time() - t0 < timeout:
        hwnd = u.FindWindowW(None, TITLE)
        if hwnd:
            buf = ctypes.create_string_buffer(16)
            u.GetWindowRect(hwnd, buf)
            l, t, r, b = struct.unpack("4i", buf.raw)
            if r - l > 200 and b - t > 200:
                return hwnd, (l, t, r, b)
        time.sleep(0.4)
    return 0, None


def park_cursor(rect):
    """Move the pointer below the window so no cell is hovered."""
    u = ctypes.windll.user32
    l, t, r, b = rect
    screen_w = u.GetSystemMetrics(0)
    screen_h = u.GetSystemMetrics(1)
    # 优先放到窗口下沿之外；下边没空间就放到左上角之外
    if b + 40 < screen_h:
        x, y = (l + r) // 2, b + 40
    elif l > 40:
        x, y = max(0, l - 40), t + 20
    else:
        x, y = screen_w - 2, screen_h - 2
    u.SetCursorPos(int(x), int(y))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("rest", nargs=argparse.REMAINDER)
    a = ap.parse_args()
    args = [x for x in a.rest if x != "--"]

    subprocess.run(["taskkill", "/IM", "di-codex.exe", "/F"], capture_output=True)
    time.sleep(1.2)
    subprocess.Popen([EXE] + args, cwd=os.path.dirname(EXE))
    hwnd, rect = find_window()
    if not hwnd:
        print("window not found")
        return 1
    time.sleep(2.5)
    park_cursor(rect)
    time.sleep(1.2)          # let egui see the leave event
    import shot_win
    shot_win.grab(hwnd, a.out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
