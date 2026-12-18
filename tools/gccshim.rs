//! gcc 转发 shim：把 cc-rs 传的 `--target=x86_64-pc-windows-gnu`
//! 改写成 zig 认识的 `-target x86_64-windows-gnu`，再转给 `zig cc`。
//!
//! 为什么需要它：rusqlite 的 bundled libsqlite3 由 cc-rs 用 C 编译器编译，
//! cc-rs 会硬塞 `--target=<rust target triple>`；zig cc 不认 `-pc-` 这种三段式
//! 里的 `pc`（报 `UnknownOperatingSystem`），必须改写。
//!
//! build.ps1 会把本文件里的 `__ZIG_PATH__` 替换成实际的 zig.exe 路径，
//! 编译成 `target/.ccshim/gcc.exe`，并让 CC 指向它。
//!
//! 为什么不写成 gcc.cmd 再转发：本机工作目录含中文（`…\游戏\…`），
//! .cmd 用 ASCII 保存会把中文路径写成 `??`，启动即失败。把路径编进 exe
//! 的字符串常量里就完全绕开了这个问题。

use std::process::{exit, Command};

const ZIG: &str = r"__ZIG_PATH__";

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(|s| s == "--").unwrap_or(false) {
        args.remove(0);
    }

    let mut out: Vec<String> = Vec::with_capacity(args.len() + 2);
    let mut i = 0usize;
    while i < args.len() {
        let a = &args[i];
        // 实测：zig cc 只接受 `--target=<triple>` 这种双横线形式，
        // 写成 `-target=…` 会被当成未知 clang 选项。所以统一改写成双横线。
        let rewritten = if let Some(t) = a.strip_prefix("--target=") {
            format!("--target={}", normalize(t))
        } else if a == "--target" {
            // 独立形式：`--target <triple>`
            if i + 1 < args.len() {
                let t = normalize(&args[i + 1]);
                i += 1;
                format!("--target={}", t)
            } else {
                a.clone()
            }
        } else if let Some(t) = a.strip_prefix("-target=") {
            format!("--target={}", normalize(t))
        } else if a.starts_with("--target=") {
            a.clone()
        } else {
            a.clone()
        };
        out.push(rewritten);
        i += 1;
    }

    let status = Command::new(ZIG).arg("cc").args(&out).status();
    match status {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("gccshim: spawn {ZIG}: {e}");
            exit(127);
        }
    }
}

/// `x86_64-pc-windows-gnu` -> `x86_64-windows-gnu`
/// `aarch64-pc-windows-msvc` -> `aarch64-windows-msvc`
fn normalize(triple: &str) -> String {
    let mut parts: Vec<&str> = triple.split('-').collect();
    if parts.len() >= 3 {
        // 去掉中间的 vendor 段（pc / unknown / w64 …）
        parts.remove(1);
    }
    parts.join("-")
}
