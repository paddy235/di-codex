# -*- coding: utf-8 -*-
"""Launch di-codex with boot filters, wait for its window, and screenshot it.

`MainWindowHandle` from .NET is a cached snapshot and can be 0 or stale right
after launch, so the handle is resolved with FindWindowW on the real window
title and polled until the client rect is non-empty.

Usage:
    python tools/shot_app.py --out docs/x.png -- --class=野蛮人 --lslot=头盔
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
                return hwnd
        time.sleep(0.4)
    return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("rest", nargs=argparse.REMAINDER)
    a = ap.parse_args()

    args = [x for x in a.rest if x != "--"]
    subprocess.run(["taskkill", "/IM", "di-codex.exe", "/F"],
                   capture_output=True)
    time.sleep(1.2)
    subprocess.Popen([EXE] + args, cwd=os.path.dirname(EXE))
    hwnd = find_window()
    if not hwnd:
        print("window not found")
        return 1
    time.sleep(2.5)            # let textures bind before grabbing
    import shot_win
    shot_win.grab(hwnd, a.out)
    return 0


if __name__ == "__main__":
    sys.exit(main())
