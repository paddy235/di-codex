# -*- coding: utf-8 -*-
"""Launch di-codex and screenshot its window, retrying until the frame is non-blank.

The original shot_app.py grabs once after a fixed sleep; on this weak machine the
first frames can still be black (wgpu/WARP first present). This variant polls the
window until the captured PNG has visible content, then writes the file.

Usage:
    python tools/shot_retry.py --out docs/x.png -- --assets=login,tab=2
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


def find_window(timeout=40.0):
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


def brightness(path):
    """rough non-black check: byte size of a PNG correlates with content here."""
    try:
        return os.path.getsize(path)
    except OSError:
        return 0


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    ap.add_argument("rest", nargs=argparse.REMAINDER)
    a = ap.parse_args()

    args = [x for x in a.rest if x != "--"]
    subprocess.run(["taskkill", "/IM", "di-codex.exe", "/F"], capture_output=True)
    time.sleep(1.5)
    out_abs = os.path.abspath(a.out)
    os.makedirs(os.path.dirname(out_abs) or ".", exist_ok=True)

    proc = subprocess.Popen([EXE] + args, cwd=os.path.dirname(EXE))
    hwnd = find_window()
    if not hwnd:
        print("window not found")
        return 1

    import shot_win
    best = 0
    for attempt in range(12):
        time.sleep(2.0)
        tmp = out_abs + ".tmp.png"
        shot_win.grab(hwnd, tmp)
        size = brightness(tmp)
        if size > best:
            best = size
            os.replace(tmp, out_abs)
        else:
            try:
                os.remove(tmp)
            except OSError:
                pass
        # 25 KB 的 PNG 基本说明画面上已经有内容了
        if best > 25000 and attempt >= 2:
            break
    print("saved", a.out, "bytes=", best, "proc=", proc.pid)
    return 0


if __name__ == "__main__":
    sys.exit(main())
