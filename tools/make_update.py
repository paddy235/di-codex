# -*- coding: utf-8 -*-
"""发布 di-codex 自更新包（exe / data / assets 分块），并生成 update.json。

与程序端（`src/update/mod.rs`）的约定：

* 包内条目路径一律是**相对安装根目录**的完整路径：
    exe  -> di-codex.exe
    data -> data/seed.json
    assets/<块> -> assets/<块>/...
  程序解包到 stage 后按同样相对路径合并回安装根，所以前缀不能省。

* `assets/VERSION` 记录每个资源块的版本，一行一条 `块名 版本`。
  程序据此逐块比较，只下载变了的块。

* 资源按**子目录**拆块：`assets/legendgear`、`assets/gems2`、`assets/cbg/prop`…
  单目录超过 `--split-mb`（默认 40MB）再按文件名哈希平分成 N 块，
  避免出现 150MB 的单块（如 cbg/essence）。

* 清单里的 `sha256` 是**压缩包本身**的摘要，程序先校验再解包。

用法：
    python tools/make_update.py 0.9.0
    python tools/make_update.py 0.9.0 --assets-only
    python tools/make_update.py 0.9.0 --base-url https://example.com/di-codex-update/
    python tools/make_update.py 0.9.0 --keep 2 --prune     # 只保留最近 2 代大包

发布到更新仓库（资源仓库，和代码仓库分开）：
    python tools/make_update.py 0.9.0 --publish ../di-codex-update --keep 2 --prune
"""
import argparse
import hashlib
import json
import os
import shutil
import sys
import time
import zipfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
RUNTIME_DATA = {"account.json", "session.json", "codex.db", "update.log",
                "codex.db-shm", "codex.db-wal"}

DIST = os.path.join(ROOT, "dist")
# Gitee 的 raw 对**超过约 10MB 的单文件**要求登录才能下载（返回
# `large file require login for access`），匿名用户取不到。
# 所以块上限压到 6MB，留足余量，保证每个包都能从 Gitee 主源直接拉。
DEFAULT_SPLIT_MB = 6.0


def sha256_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def short(v):
    return v[:12]


def group_of(rel):
    """`assets/cbg/prop/x.png` -> `assets/cbg/prop`。"""
    d = os.path.dirname(rel).replace("\\", "/")
    return d or "assets"


def split_oversized(entries, split_mb):
    """把单个块里体积过大的部分再按文件名哈希拆开，保证每块 < split_mb。"""
    limit = split_mb * 1024 * 1024
    total = sum(os.path.getsize(p) for _, p in entries)
    if total <= limit or len(entries) < 2:
        return {"": entries}
    # 贪心装箱：按名字哈希排序后依次塞进当前桶，超限就开新桶。
    # 不用「固定 N 份按哈希取模」——那样遇到大小不均的目录仍会超限。
    buckets = [[]]
    used = [0]
    for arc, src in sorted(entries, key=lambda e: hashlib.sha1(e[0].encode()).hexdigest()):
        size = os.path.getsize(src)
        if used[-1] + size > limit and buckets[-1]:
            buckets.append([])
            used.append(0)
        buckets[-1].append((arc, src))
        used[-1] += size
    return {"part%d" % (i + 1): v for i, v in enumerate(buckets) if v}


def collect_asset_groups(assets_dir, split_mb):
    """-> {块名: [(arc, src)]}，块名是相对 `assets/` 的目录路径。"""
    groups = {}
    for dirpath, _dirs, files in os.walk(assets_dir):
        for f in files:
            if f == "VERSION" and os.path.abspath(dirpath) == os.path.abspath(assets_dir):
                continue
            full = os.path.join(dirpath, f)
            rel = os.path.relpath(full, assets_dir).replace("\\", "/")
            d = os.path.dirname(rel).replace("\\", "/")
            groups.setdefault(d, []).append(("assets/" + rel, full))

    out = {}
    for d, entries in groups.items():
        sub = split_oversized(entries, split_mb)
        for suffix, ents in sub.items():
            name = d if not suffix else (d + "/" + suffix)
            out[name] = ents
    return out


def group_version(entries):
    """块版本 = 块内 (路径, 大小, sha256) 排序后的摘要前 12 位。"""
    items = sorted(
        (arc, os.path.getsize(src), sha256_file(src)) for arc, src in entries
    )
    h = hashlib.sha256()
    for arc, size, digest in items:
        h.update(b"%s\0%d\0%s\n" % (arc.encode("utf-8"), size, digest.encode("ascii")))
    return short(h.hexdigest())


def write_zip(out_path, entries):
    if os.path.exists(out_path):
        os.remove(out_path)
    with zipfile.ZipFile(out_path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for arc, src in sorted(entries):
            z.write(src, arc.replace("\\", "/"))
    return os.path.getsize(out_path)


def pkg_version():
    with open(os.path.join(ROOT, "Cargo.toml"), "r", encoding="utf-8") as f:
        for line in f:
            if line.startswith("version"):
                return line.split("=", 1)[1].strip().strip('"')
    return ""


def prune_old(out_dir, version, keep):
    """只保留最近 keep 代的大包（资源包），文本类数据包全留。

    判断“代”用包名里的版本号；`--prune` 才真的删。
    """
    names = [n for n in os.listdir(out_dir) if n.endswith(".zip")]
    versions = sorted({n.split("-")[1] for n in names if n.startswith("di-codex-")},
                      key=lambda v: [int(x) if x.isdigit() else x for x in v.replace(".", " ").split()])
    drop = set(versions[:-keep]) if keep > 0 else set()
    removed, kept = [], []
    for n in names:
        try:
            v = n.split("-")[1]
        except IndexError:
            continue
        # 文本类（数据、exe）体积小，全留；只清资源包
        if v in drop and "-assets-" in n:
            removed.append(n)
        else:
            kept.append(n)
    return removed, kept


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("version")
    ap.add_argument("--no-exe", action="store_true")
    ap.add_argument("--no-data", action="store_true")
    ap.add_argument("--no-assets", action="store_true")
    ap.add_argument("--assets-only", action="store_true", help="只发资源块")
    ap.add_argument("--base-url", default="", help="包地址前缀（更新仓库的 raw 根）")
    ap.add_argument("--out", default="", help="输出目录，默认 _updates/<版本>")
    ap.add_argument("--publish", default="", help="直接写进这个更新仓库目录")
    ap.add_argument("--split-mb", type=float, default=DEFAULT_SPLIT_MB)
    ap.add_argument("--keep", type=int, default=2, help="资源包保留最近几代")
    ap.add_argument("--prune", action="store_true", help="真的删除超出 keep 的旧资源包")
    ap.add_argument("--notes", default="", help="清单里带的更新说明（markdown）")
    args = ap.parse_args()

    ver = args.version
    if args.assets_only:
        args.no_exe = args.no_data = True

    if not args.no_exe and pkg_version() != ver:
        print("!! Cargo.toml 是 %s，与发布版本 %s 不一致" % (pkg_version(), ver))
        return 2

    out_dir = args.publish or args.out or os.path.join(ROOT, "_updates", ver)
    os.makedirs(out_dir, exist_ok=True)

    components = {}
    asset_groups = {}

    # ---- exe ----
    if not args.no_exe:
        exe = os.path.join(DIST, "di-codex.exe")
        if not os.path.exists(exe):
            raise SystemExit("dist/di-codex.exe 不存在，先跑 tools/build.ps1")
        name = "di-codex-%s-exe.zip" % ver
        size = write_zip(os.path.join(out_dir, name), [("di-codex.exe", exe)])
        components["exe"] = {
            "version": ver, "url": name, "sha256": sha256_file(os.path.join(out_dir, name)),
            "size": size, "kind": "zip", "scheme": "semver",
            "notes": "程序本体（需重启）",
        }

    # ---- data ----
    if not args.no_data:
        seed = os.path.join(DIST, "data", "seed.json")
        if not os.path.exists(seed):
            raise SystemExit("dist/data/seed.json 不存在")
        # data/ 下所有 json 都要进更新包 —— 2026-12-24 发现之前只打 seed.json，
        # 导致 rune_affix_pools.json（符文词条池）等文件通过自更新永远下发不到用户。
        data_dir = os.path.join(DIST, "data")
        members = [("data/seed.json", seed)]
        for f in sorted(os.listdir(data_dir)):
            if not f.endswith(".json") or f == "seed.json":
                continue
            if f in RUNTIME_DATA:
                continue
            members.append(("data/" + f, os.path.join(data_dir, f)))
        # 版本号 = 所有成员文件 hash 的组合，任一文件变就换版本
        h = hashlib.sha256()
        for arc, full in members:
            h.update(arc.encode())
            h.update(sha256_file(full).encode())
        dver = "v" + h.hexdigest()[:11]
        name = "di-codex-%s-data-%s.zip" % (ver, dver)
        size = write_zip(os.path.join(out_dir, name), members)
        components["data"] = {
            "version": dver, "url": name, "sha256": sha256_file(os.path.join(out_dir, name)),
            "size": size, "kind": "zip", "scheme": "hash",
            "notes": "图鉴数据（纯文本，全部历史都保留在更新仓库里）",
        }

    # ---- assets（按目录分块）----
    if not args.no_assets:
        assets_dir = os.path.join(DIST, "assets")
        if not os.path.isdir(assets_dir):
            raise SystemExit("dist/assets 不存在")
        groups = collect_asset_groups(assets_dir, args.split_mb)
        vers = {}
        for gname, entries in sorted(groups.items()):
            gver = group_version(entries)
            vers[gname] = gver
            safe = gname.replace("/", "_") or "_root"
            name = "assets-%s-%s.zip" % (safe, gver[:8])
            path = os.path.join(out_dir, name)
            size = write_zip(path, entries)
            asset_groups[gname] = {
                "version": gver, "url": name,
                "sha256": sha256_file(path), "size": size,
                "kind": "zip", "scheme": "hash",
                "notes": "%d 个文件" % len(entries),
            }
        # VERSION 文件写回 dist，打包发布 zip 时跟着走
        with open(os.path.join(assets_dir, "VERSION"), "w", encoding="ascii", newline="\n") as f:
            for k in sorted(vers):
                f.write("%s %s\n" % (k, vers[k]))
        print("资源块 %d 个，合计 %.1f MB" % (
            len(asset_groups), sum(v["size"] for v in asset_groups.values()) / 1024 / 1024))

    # ---- 清单 ----
    manifest = {
        "app": "di-codex",
        "version": ver,
        "released": time.strftime("%Y-%m-%d %H:%M:%S"),
        "notes": args.notes[:8000],
        "components": components,
        "asset_groups": asset_groups,
    }
    if args.base_url:
        manifest["base_url"] = args.base_url
    mpath = os.path.join(out_dir, "update.json")
    with open(mpath, "w", encoding="utf-8", newline="\n") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=2)
        f.write("\n")

    # 更新仓库里的历史清单（方便回滚 / 查旧版）
    hist = os.path.join(out_dir, "history")
    os.makedirs(hist, exist_ok=True)
    shutil.copyfile(mpath, os.path.join(hist, "update-%s.json" % ver))

    print("输出目录:", out_dir)
    for k, v in components.items():
        print("  %-6s v%-14s %8.1f KB  %s" % (k, v["version"], v["size"] / 1024, v["url"]))
    print("  资源块  %-14s %8.1f MB  %d 个" % (
        "", sum(v["size"] for v in asset_groups.values()) / 1024 / 1024, len(asset_groups)))
    print("  清单    :", mpath)

    if args.prune or args.keep:
        removed, kept = prune_old(out_dir, ver, args.keep)
        if removed and args.prune:
            for n in removed:
                os.remove(os.path.join(out_dir, n))
            print("  已清理旧资源包 %d 个（保留最近 %d 代）" % (len(removed), args.keep))
        elif removed:
            print("  可清理（加 --prune 生效）: %s" % ", ".join(removed[:5]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
