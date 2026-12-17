import ctypes, ctypes.wintypes as w
user32 = ctypes.windll.user32
res = []
@ctypes.WINFUNCTYPE(ctypes.c_bool, w.HWND, w.LPARAM)
def cb(hwnd, _):
    n = user32.GetWindowTextLengthW(hwnd)
    if n:
        b = ctypes.create_unicode_buffer(n + 1)
        user32.GetWindowTextW(hwnd, b, n + 1)
        res.append((hwnd, b.value))
    return True
user32.EnumWindows(cb, 0)
for h, t in res:
    if 'codex' in t.lower() or '图鉴' in t:
        print(h, repr(t))
