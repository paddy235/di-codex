# -*- coding: utf-8 -*-
"""抓 di-codex 窗口整窗截图（不抢前台，可对最小化窗口先恢复）。

用法: python _cap.py out.png
"""
import ctypes
import ctypes.wintypes as w
import sys
import time

from PIL import Image

user32 = ctypes.windll.user32
gdi32 = ctypes.windll.gdi32
PW_RENDERFULLCONTENT = 0x2


def find(title_part="暗黑不朽图鉴"):
    out = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, w.HWND, w.LPARAM)
    def cb(hwnd, _):
        n = user32.GetWindowTextLengthW(hwnd)
        if n:
            b = ctypes.create_unicode_buffer(n + 1)
            user32.GetWindowTextW(hwnd, b, n + 1)
            if title_part in b.value:
                out.append(hwnd)
        return True

    user32.EnumWindows(cb, 0)
    return out


def rect(hwnd):
    r = w.RECT()
    user32.GetWindowRect(hwnd, ctypes.byref(r))
    return r.left, r.top, r.right - r.left, r.bottom - r.top


def capture(hwnd, path):
    if user32.IsIconic(hwnd):
        user32.ShowWindow(hwnd, 9)
        time.sleep(1.0)
    x, y, ww, hh = rect(hwnd)
    if ww <= 0 or hh <= 0:
        raise SystemExit("窗口尺寸为 0，无法截图")
    hdc = user32.GetWindowDC(hwnd)
    mem = gdi32.CreateCompatibleDC(hdc)
    bmp = gdi32.CreateCompatibleBitmap(hdc, ww, hh)
    gdi32.SelectObject(mem, bmp)
    if not user32.PrintWindow(hwnd, mem, PW_RENDERFULLCONTENT):
        gdi32.BitBlt(mem, 0, 0, ww, hh, hdc, 0, 0, 0x00CC0020)

    class BI(ctypes.Structure):
        _fields_ = [("biSize", ctypes.c_uint32), ("biWidth", ctypes.c_int32),
                    ("biHeight", ctypes.c_int32), ("biPlanes", ctypes.c_uint16),
                    ("biBitCount", ctypes.c_uint16), ("biCompression", ctypes.c_uint32),
                    ("biSizeImage", ctypes.c_uint32), ("biXPelsPerMeter", ctypes.c_int32),
                    ("biYPelsPerMeter", ctypes.c_int32), ("biClrUsed", ctypes.c_uint32),
                    ("biClrImportant", ctypes.c_uint32)]

    bi = BI()
    bi.biSize = ctypes.sizeof(BI)
    bi.biWidth = ww
    bi.biHeight = -hh
    bi.biPlanes = 1
    bi.biBitCount = 32
    buf = ctypes.create_string_buffer(ww * hh * 4)
    gdi32.GetDIBits(mem, bmp, 0, hh, buf, ctypes.byref(bi), 0)
    img = Image.frombuffer("RGBA", (ww, hh), buf.raw, "raw", "BGRA", 0, 1)
    img.convert("RGB").save(path)
    gdi32.DeleteObject(bmp)
    gdi32.DeleteDC(mem)
    user32.ReleaseDC(hwnd, hdc)
    return ww, hh


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "_cap.png"
    hs = find()
    if not hs:
        raise SystemExit("未找到窗口")
    print("hwnd", hs[0], "rect", rect(hs[0]))
    print("saved", out, capture(hs[0], out))
