//! ar 转发 shim：把 cc-rs 的静态库归档请求转给 `zig ar`。
//!
//! 由 build.ps1 把 `__ZIG_PATH__` 替换成实际 zig.exe 路径后编译成
//! `target/.ccshim/ar.exe`，并设置 AR 环境变量指向它。

use std::process::{exit, Command};

const ZIG: &str = r"__ZIG_PATH__";

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Command::new(ZIG).arg("ar").args(&args).status() {
        Ok(s) => exit(s.code().unwrap_or(1)),
        Err(e) => {
            eprintln!("arshim: spawn {ZIG}: {e}");
            exit(127);
        }
    }
}
