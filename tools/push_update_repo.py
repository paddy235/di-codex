# -*- coding: utf-8 -*-
"""用 Gitee API 逐文件上传更新资产（绕开 git push 的大包 TLS 中断）。

用法：
    python tools/push_update_repo.py --repo D:/work/rust/di-codex-update \
        --owner paddy235 --name di-codex-update --token <token>

为什么不用 git push：218 MB 走一次 push 时 Gitee 侧 TLS 经常在握手后立刻断开
（error:0A000126 unexpected eof）。API 单文件上传（<= 20 MB/次，base64）稳定得多，
失败可以只重传那一个文件。
"""
import argparse
import base64
import json
import os
import sys
import time
import urllib.parse
import urllib.request

API = "https://gitee.com/api/v5"


def req(method, url, token, payload=None, timeout=600):
    data = None
    headers = {}
    if payload is not None:
        data = json.dumps(payload).encode("utf-8")
        headers["Content-Type"] = "application/json;charset=UTF-8"
    if token:
        headers["Authorization"] = "token " + token
    r = urllib.request.Request(url, data=data, headers=headers, method=method)
    with urllib.request.urlopen(r, timeout=timeout) as resp:
        return json.loads(resp.read().decode("utf-8"))


def existing(owner, name, token):
    """已有文件 → sha，用来判断是否重复上传。"""
    out = {}
    try:
        files = req("GET", "%s/repos/%s/%s/contents?access_token=%s" % (API, owner, name, token), token)
        for f in files:
            out[f["path"]] = f.get("sha")
    except Exception as e:
        print("列目录失败:", e)
    return out


def ensure_branch(owner, name, token, branch):
    """Gitee 的默认分支可能是 master；统一建一个 main 分支给程序用。"""
    try:
        req("POST", "%s/repos/%s/%s/branches?access_token=%s" % (API, owner, name, token), token,
            {"branch_name": branch, "refs": "master"})
        print("已创建分支", branch)
    except Exception as e:
        print("建分支跳过:", str(e)[:120])


def upload(owner, name, token, branch, path, full, sha_map):
    cur = sha_map.get(path)
    b64 = base64.b64encode(open(full, "rb").read()).decode("ascii")
    url = "%s/repos/%s/%s/contents/%s?access_token=%s" % (
        API, owner, name, urllib.parse.quote(path), token)
    if not branch:
        url += "&branch=master"
    payload = {"content": b64, "message": ("update " if cur else "add ") + path}
    if cur:
        payload["sha"] = cur
        return req("PUT", url, token, payload)
    return req("POST", url, token, payload)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    ap.add_argument("--owner", default="paddy235")
    ap.add_argument("--name", default="di-codex-update")
    ap.add_argument("--token", required=True)
    ap.add_argument("--branch", default="", help="留空=仓库默认分支")
    ap.add_argument("--order", default="small", choices=["small", "big"])
    a = ap.parse_args()

    files = []
    for f in os.listdir(a.repo):
        p = os.path.join(a.repo, f)
        if os.path.isfile(p) and (f.endswith(".zip") or f.endswith(".json") or f.endswith(".md")):
            files.append((os.path.getsize(p), f, p))
    files.sort(reverse=(a.order == "big"))

    sha_map = existing(a.owner, a.name, a.token)
    ok = fail = skip = 0
    for size, f, p in files:
        try:
            upload(a.owner, a.name, a.token, a.branch, f, p, sha_map)
            ok += 1
            print("  ok   %-42s %7.1f MB" % (f, size / 1048576))
        except Exception as e:
            if "already exist" in str(e) or "same content" in str(e):
                skip += 1
                print("  skip %-42s" % f)
            else:
                fail += 1
                print("  FAIL %-42s %s" % (f, str(e)[:160]))
                time.sleep(2)
    print("上传完成: ok=%d skip=%d fail=%d" % (ok, skip, fail))
    return 1 if fail else 0


if __name__ == "__main__":
    sys.exit(main())
