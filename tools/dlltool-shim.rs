//! 把 dlltool 调用转发给 zig 内置的 llvm-dlltool。
//!
//! 为什么需要它：rustc 在 x86_64-pc-windows-gnu 目标上要用 dlltool 生成
//! 导入库（.lib）。rustup 自带的 dlltool 依赖 GNU as，而这台机器上没有
//! 完整 mingw 工具链；zig 自带 llvm-dlltool，功能等价且自包含。
//!
//! 编译：rustc -O -C linker=rust-lld -o dlltool.exe tools\dlltool-shim.rs

use std::process::{exit, Command};

/// zig 可执行文件位置，可用环境变量 DI_ZIG 覆盖。
fn zig_path() -> String {
    std::env::var("DI_ZIG").unwrap_or_else(|_| {
        r"D:\work\rust\zig\zig-x86_64-windows-0.17.1\zig.exe".to_string()
    })
}

fn main() {
    let zig = zig_path();
    if !std::path::Path::new(&zig).exists() {
        eprintln!("dlltool-shim: 找不到 zig ({zig})，请设置环境变量 DI_ZIG");
        exit(127);
    }

    let args: Vec<String> = std::env::args().skip(1).collect();
    match Command::new(&zig).arg("dlltool").args(&args).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("dlltool-shim: 调用 zig 失败: {e}");
            exit(127);
        }
    }
}
