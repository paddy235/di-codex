# -*- coding: utf-8 -*-
"""Package a release zip for di-codex with the layout the app expects.

The exe resolves resources **relative to itself**:
    <exe dir>/assets/...
    <exe dir>/data/seed.json
    <exe dir>/data/codex.db      (created on first run)

`Compress-Archive -Path dist\\data\\seed.json` flattens that file to the archive
root, which silently breaks the first-run seed (the app then falls back to the
compiled-in CARGO_MANIFEST_DIR path and ships an empty-looking DB). Build the
archive explicitly instead so every entry keeps its relative path.

Usage:
    python tools/pack_release.py 0.7.0
"""
import os
import sys
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
# 打包目录里不该出现在发布包中的资源子目录：
#   cbg/  外部脚本生成的临时抓图目录（206 MB，与图鉴无关）
EXCLUDE_DIRS = {"cbg"}

# 运行时生成的 data 文件，不打进发布包（首运行会自建）
RUNTIME_DATA = {"account.json", "session.json", "codex.db", "update.log",
                "codex.db-shm", "codex.db-wal"}


def main():
    ver = sys.argv[1] if len(sys.argv) > 1 else "0.0.0"
    dist = os.path.join(ROOT, "dist")
    out = os.path.join(ROOT, "di-codex-v%s-win64.zip" % ver)
    if os.path.exists(out):
        os.remove(out)

    exe = os.path.join(dist, "di-codex.exe")
    seed = os.path.join(dist, "data", "seed.json")
    assets = os.path.join(dist, "assets")
    for p in (exe, seed, assets):
        if not os.path.exists(p):
            raise SystemExit("missing: %s" % p)

    n_png = 0
    with zipfile.ZipFile(out, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        z.write(exe, "di-codex.exe")
        # data/ 下所有 json 都要进包 —— 2026-12-24 发现只打 seed.json，
        # 导致 rune_affix_pools.json（符文词条池）等运行时数据在发布包里缺失。
        data_dir = os.path.join(dist, "data")
        packed_data = []
        for f in sorted(os.listdir(data_dir)):
            if not f.endswith(".json"):
                continue
            # 运行时会生成的，不打进包
            if f in RUNTIME_DATA:
                continue
            z.write(os.path.join(data_dir, f), "data/" + f)
            packed_data.append(f)
        for dirpath, _dirs, files in os.walk(assets):
            rel_dir = os.path.relpath(dirpath, assets).replace("\\", "/")
            if rel_dir.split("/")[0] in EXCLUDE_DIRS:
                continue
            for f in sorted(files):
                full = os.path.join(dirpath, f)
                rel = os.path.relpath(full, dist).replace("\\", "/")
                z.write(full, rel)
                if f.endswith(".png"):
                    n_png += 1

    size = os.path.getsize(out) / 1024 / 1024
    with zipfile.ZipFile(out) as z:
        names = z.namelist()
    print("wrote %s (%.1f MB, %d entries, %d png)" % (out, size, len(names), n_png))
    print("  exe        :", "di-codex.exe" in names)
    print("  seed       :", "data/seed.json" in names)
    print("  data files :", [n for n in names if n.startswith("data/")])
    print("  assets root:", any(n.startswith("assets/") for n in names))
    bad = [n for n in names if n in ("seed.json",) or n.startswith("dist/")]
    if bad:
        print("!! wrong layout:", bad[:5])
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
