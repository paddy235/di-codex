//! 把 cc-rs 的 `ar` 调用转发给 `zig ar`（LLVM Archiver）。
//!
//! 编译：rustc -O -C linker=rust-lld -o ar.exe tools\ar-shim.rs

use std::process::{exit, Command};

fn zig_path() -> String {
    std::env::var("DI_ZIG").unwrap_or_else(|_| {
        r"D:\work\rust\zig\zig-x86_64-windows-0.17.1\zig.exe".to_string()
    })
}

fn main() {
    let zig = zig_path();
    if !std::path::Path::new(&zig).exists() {
        eprintln!("ar-shim: 找不到 zig ({zig})，请设置环境变量 DI_ZIG");
        exit(127);
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Command::new(&zig).arg("ar").args(&args).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("ar-shim: 调用 zig ar 失败: {e}");
            exit(127);
        }
    }
}
