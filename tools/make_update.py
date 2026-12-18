# -*- coding: utf-8 -*-
"""发布 di-codex 自更新包：exe / data / assets 三块各自独立成 zip，外加 update.json。

设计约定（与 `src/update/mod.rs` 一一对应）：

* 每个 zip 的条目路径都是**相对发布根目录**的完整路径：
    exe.zip      -> di-codex.exe
    data.zip     -> data/seed.json
    assets.zip   -> assets/...（含 assets/VERSION）
  程序解包到 stage/<组件>/ 后按同样相对路径合并回安装目录，所以条目路径
  不能省略 data/、assets/ 前缀。

* `assets/VERSION` 是图标资源的版本号，程序读它和清单比；
  本工具默认按内容摘要生成，也可以 `--assets-version=` 手填。

* `update.json` 里的 sha256 是**压缩包文件本身**的摘要，程序下载后先校验再解。

用法：
    python tools/make_update.py 0.9.0
    python tools/make_update.py 0.9.0 --no-assets          # 只发 exe + data
    python tools/make_update.py 0.9.0 --assets-version 2026.12.18.1
    python tools/make_update.py 0.9.0 --base-url https://example.com/di-codex/
"""
import argparse
import hashlib
import io
import json
import os
import sys
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
DIST = os.path.join(ROOT, "dist")


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def content_version(assets_dir):
    """图标资源版本：按 (相对路径, 大小, sha256) 排序后取摘要前 12 位。

    只关心内容变没变，所以不含时间戳、也排除 VERSION 文件自身。
    """
    items = []
    for dirpath, _dirs, files in os.walk(assets_dir):
        for f in files:
            if f == "VERSION" and os.path.dirname(dirpath) == os.path.dirname(assets_dir):
                continue
            full = os.path.join(dirpath, f)
            rel = os.path.relpath(full, assets_dir).replace("\\", "/")
            if rel == "VERSION":
                continue
            items.append((rel, os.path.getsize(full), sha256_file(full)))
    items.sort()
    h = hashlib.sha256()
    for rel, size, digest in items:
        h.update(b"%s\0%d\0%s\n" % (rel.encode("utf-8"), size, digest.encode("ascii")))
    return h.hexdigest()[:12], len(items)


def seed_version():
    """数据版本 = data/seed.json 的内容摘要前 12 位。

    与程序 `src/update/mod.rs::data_version()` 完全一致：不用 JSON 里的
    `seed_version` 字段（它由数据生成器维护，出现过内容改了版本号没动的情况）。
    """
    p = os.path.join(DIST, "data", "seed.json")
    return sha256_file(p)[:12]


def write_zip(out_path, entries):
    """entries: [(archive_path, source_path)]，按字典序写，保证可复现。"""
    if os.path.exists(out_path):
        os.remove(out_path)
    with zipfile.ZipFile(out_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for arc, src in sorted(entries):
            # 统一用 / 分隔，否则 Windows 下解包路径会歪
            z.write(src, arc.replace("\\", "/"))
    return os.path.getsize(out_path)


def collect_assets():
    assets = os.path.join(DIST, "assets")
    out = []
    for dirpath, _dirs, files in os.walk(assets):
        for f in files:
            full = os.path.join(dirpath, f)
            rel = os.path.relpath(full, DIST).replace("\\", "/")
            out.append((rel, full))
    return out


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("version", help="程序版本号，必须与 exe 实际编译版本一致")
    ap.add_argument("--no-exe", action="store_true")
    ap.add_argument("--no-data", action="store_true")
    ap.add_argument("--no-assets", action="store_true")
    ap.add_argument("--assets-version", default="")
    ap.add_argument("--data-version", default="")
    ap.add_argument("--base-url", default="", help="update.json 里的包地址前缀")
    ap.add_argument("--out", default="", help="输出目录，默认仓库根 _updates/<version>")
    ap.add_argument("--no-notes", action="store_true", help="不读 docs/release-v<版本>.md")
    args = ap.parse_args()

    ver = args.version
    if not os.path.isdir(DIST):
        raise SystemExit("没有 dist 目录，先跑 tools/build.ps1")
    exe = os.path.join(DIST, "di-codex.exe")
    if not os.path.exists(exe):
        raise SystemExit("dist/di-codex.exe 不存在")

    # 校验 exe 的真实版本，防止发出去的清单说是 0.9.0、包里却是 0.8.0
    cargo_toml = os.path.join(ROOT, "Cargo.toml")
    with open(cargo_toml, "r", encoding="utf-8") as f:
        for line in f:
            if line.startswith("version"):
                pkg_ver = line.split("=", 1)[1].strip().strip('"')
                break
        else:
            pkg_ver = ""
    if args.no_exe is False and pkg_ver != ver:
        print("!! Cargo.toml 版本是 %s，与发布版本 %s 不一致（--no-exe 可跳过）" % (pkg_ver, ver))
        return 2

    out_dir = args.out or os.path.join(ROOT, "_updates", ver)
    os.makedirs(out_dir, exist_ok=True)

    # 先把 data 的版本算出来：包名和清单都要用它
    dver = args.data_version or seed_version()

    comps = {}

    if not args.no_exe:
        name = "di-codex-%s-exe.zip" % ver
        path = os.path.join(out_dir, name)
        size = write_zip(path, [("di-codex.exe", exe)])
        comps["exe"] = {
            "version": ver,
            "url": name,
            "sha256": sha256_file(path),
            "size": size,
            "kind": "zip",
            "notes": "程序本体（下载后替换 di-codex.exe，需重启）",
        }

    if not args.no_data:
        seed = os.path.join(DIST, "data", "seed.json")
        if not os.path.exists(seed):
            raise SystemExit("dist/data/seed.json 不存在")
        name = "di-codex-%s-data-%s.zip" % (ver, dver)
        path = os.path.join(out_dir, name)
        size = write_zip(path, [("data/seed.json", seed)])
        comps["data"] = {
            "version": dver,
            "url": name,
            "sha256": sha256_file(path),
            "size": size,
            "kind": "zip",
            # 内容指纹：只比“同不同”，没有大小关系
            "scheme": "hash",
            "notes": "图鉴数据；exe 按 seed_version 自动重建数据库（不动历史记录以外的用户数据）",
        }

    assets_ver = ""
    if not args.no_assets:
        assets_dir = os.path.join(DIST, "assets")
        if not os.path.isdir(assets_dir):
            raise SystemExit("dist/assets 不存在")
        auto_ver, n = content_version(assets_dir)
        assets_ver = args.assets_version or auto_ver
        # 版本文件写回 dist/assets/VERSION，打包进去后程序读得到
        with open(os.path.join(assets_dir, "VERSION"), "w", encoding="ascii") as f:
            f.write(assets_ver + "\n")
        entries = collect_assets()
        name = "di-codex-%s-assets-%s.zip" % (ver, assets_ver[:8])
        path = os.path.join(out_dir, name)
        size = write_zip(path, entries)
        comps["assets"] = {
            "version": assets_ver,
            "url": name,
            "sha256": sha256_file(path),
            "size": size,
            "kind": "zip",
            "scheme": "hash",
            "notes": "图标资源（%d 个文件），替换 assets/ 下的同名文件" % n,
        }

    notes = ""
    if not args.no_notes:
        md = os.path.join(ROOT, "docs", "release-v%s.md" % ver)
        if os.path.exists(md):
            with open(md, "r", encoding="utf-8") as f:
                notes = f.read().strip()

    manifest = {
        "app": "di-codex",
        "version": ver,
        "released": "",
        "notes": notes[:8000],
        "base_url": args.base_url,
        "components": comps,
    }
    if not args.base_url:
        manifest.pop("base_url")

    mpath = os.path.join(out_dir, "update.json")
    with open(mpath, "w", encoding="utf-8", newline="\n") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
        f.write("\n")

    print("输出目录:", out_dir)
    for k, v in comps.items():
        print("  %-7s v%-14s %8.1f KB  %s" % (k, v["version"], v["size"] / 1024, v["url"]))
    print("  清单    :", mpath)
    if not args.base_url:
        print("  提示    : 未指定 --base-url，程序会按 update.json 所在目录解析相对地址")
    return 0


if __name__ == "__main__":
    sys.exit(main())
