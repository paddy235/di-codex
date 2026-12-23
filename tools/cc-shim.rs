//! 把 cc-rs 的 gcc 调用转发给 `zig cc`，并做目标三元组映射。
//!
//! 为什么需要它：rusqlite 的 bundled 特性要用 C 编译器编译 sqlite3.c。
//! 本机没有 mingw gcc / MSVC，但装了 zig。cc-rs 会按 GCC 习惯传
//! `--target=x86_64-pc-windows-gnu`（Rust 三元组），而 zig 只认
//! `x86_64-windows-gnu`（LLVM 风格），直接透传会报 UnknownOperatingSystem。
//!
//! 编译：rustc -O -C linker=rust-lld -o gcc.exe tools\cc-shim.rs

use std::process::{exit, Command};

fn zig_path() -> String {
    std::env::var("DI_ZIG").unwrap_or_else(|_| {
        r"D:\work\rust\zig\zig-x86_64-windows-0.17.1\zig.exe".to_string()
    })
}

/// Rust 三元组 → zig 目标名。
fn map_target(arg: &str) -> String {
    let t = arg.to_string();
    t.replace("x86_64-pc-windows-gnu", "x86_64-windows-gnu")
        .replace("aarch64-pc-windows-gnu", "aarch64-windows-gnu")
        .replace("i686-pc-windows-gnu", "x86-windows-gnu")
}

fn main() {
    let zig = zig_path();
    if !std::path::Path::new(&zig).exists() {
        eprintln!("cc-shim: 找不到 zig ({zig})，请设置环境变量 DI_ZIG");
        exit(127);
    }

    let mut out: Vec<String> = Vec::new();
    for a in std::env::args().skip(1) {
        if let Some(rest) = a.strip_prefix("--target=") {
            out.push(format!("--target={}", map_target(rest)));
        } else {
            out.push(map_target(&a));
        }
    }

    match Command::new(&zig).arg("cc").args(&out).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("cc-shim: 调用 zig cc 失败: {e}");
            exit(127);
        }
    }
}
