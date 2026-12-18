# 构建暗黑不朽图鉴（Windows 单文件可执行，静态链接，复制即用）
#
# 用法：
#   .\tools\build.ps1              # release
#   .\tools\build.ps1 -Debug       # debug（带控制台窗口，便于看日志）
#   .\tools\build.ps1 -Clean       # 先清理
#
param(
    [switch]$Debug,
    [switch]$Clean
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
Set-Location $root

function Find-File($candidates) {
    foreach ($c in $candidates) { if (Test-Path $c) { return $c } }
    return $null
}

# --- 定位 Rust ---
$cargo = Find-File @(
    "$env:USERPROFILE\.cargo\bin\cargo.exe"
)
if (-not $cargo) { throw "未找到 cargo.exe，请先安装 Rust" }
$cargoBin = Split-Path $cargo
$env:PATH = "$cargoBin;$env:PATH"

# --- 定位 C 编译器（rusqlite bundled 需要）---
# 查找顺序：$env:ZIG_PATH → PATH 上的 zig → 常见安装位置。
# 没有 zig 时会退回 PATH 上的 gcc.exe（装了 MSYS2 / MinGW 即可）。
$zig = Find-File @(
    $env:ZIG_PATH,
    "$env:LOCALAPPDATA\rust-bootstrap\zig\zig.exe",
    "$env:USERPROFILE\zig\zig.exe"
)
if (-not $zig) {
    $onPath = Get-Command zig.exe -ErrorAction SilentlyContinue
    if ($onPath) { $zig = $onPath.Source }
}

if ($zig) {
    Write-Host "[build] C 编译器: $zig (zig cc)" -ForegroundColor DarkGray
    # cc-rs 按名字找 gcc.exe，而且会硬塞 `--target=x86_64-pc-windows-gnu`；
    # zig cc 不认三段式里的 `pc` 段（报 UnknownOperatingSystem），
    # 所以必须用 tools/gccshim.rs 这个真 exe 转发并改写参数（.cmd 不行）。
    $shimDir = Join-Path $root 'target\.ccshim'
    New-Item -ItemType Directory -Force -Path $shimDir | Out-Null
    $gccShim = Join-Path $shimDir 'gcc.exe'
    $stampFile = Join-Path $shimDir 'gcc.ok'
    $need = $true
    if (Test-Path $stampFile) {
        $stamp = (Get-Content $stampFile -Raw).Trim()
        if ($stamp -eq $zig -and (Test-Path $gccShim)) { $need = $false }
    }
    if ($need) {
        $rsSrc = Join-Path $root 'tools\gccshim.rs'
        $rustc = Find-File @("$env:USERPROFILE\.cargo\bin\rustc.exe")
        if (-not $rustc) { throw "未找到 rustc，无法编译 gcc 转发 shim" }
        # 把 zig 路径编进源码常量（工作目录含中文，不能用 .cmd 传路径）
        $rsGen = Join-Path $shimDir 'gccshim_gen.rs'
        (Get-Content $rsSrc -Raw -Encoding UTF8).Replace('__ZIG_PATH__', $zig) |
            Set-Content -Path $rsGen -Encoding UTF8
        & $rustc -O -o $gccShim $rsGen
        if ($LASTEXITCODE -ne 0) { throw "编译 gcc 转发 shim 失败" }
        Set-Content -Path $stampFile -Value $zig -Encoding utf8
    }
    $env:CC = $gccShim
    $env:CC_x86_64_pc_windows_gnu = $gccShim
    # cc-rs 归档静态库要 ar；zig 自带（`zig ar`），同样做成真 exe 转发
    $arShim = Join-Path $shimDir 'ar.exe'
    $arStamp = Join-Path $shimDir 'ar.ok'
    if (-not (Test-Path $arStamp) -or -not (Test-Path $arShim)) {
        $rsAr = Join-Path $root 'tools\arshim.rs'
        $rustc = Find-File @("$env:USERPROFILE\.cargo\bin\rustc.exe")
        $rsGenAr = Join-Path $shimDir 'arshim_gen.rs'
        (Get-Content $rsAr -Raw -Encoding UTF8).Replace('__ZIG_PATH__', $zig) |
            Set-Content -Path $rsGenAr -Encoding UTF8
        & $rustc -O -o $arShim $rsGenAr
        if ($LASTEXITCODE -ne 0) { throw "编译 ar 转发 shim 失败" }
        Set-Content -Path $arStamp -Value $zig -Encoding utf8
    }
    $env:AR = $arShim
    $env:PATH = "$shimDir;$env:PATH"
} else {
    $g = Get-Command gcc.exe -ErrorAction SilentlyContinue
    if ($g) {
        Write-Host "[build] C 编译器: $($g.Source)" -ForegroundColor DarkGray
        $env:CC = $g.Source
    } else {
        Write-Warning "[build] 未找到 C 编译器（zig 或 gcc），rusqlite 将编译失败"
    }
}

# --- dlltool ---
# rustc 在 Windows GNU 目标下用 dlltool 生成导入库。实测：
#   * rustup 自带 self-contained\dlltool.exe 能跑 --version，但真正生成导入库时
#     报 `CreateProcess` 失败（缺依赖 DLL），**不能用**；
#   * 经 zig dlltool 转发的 shim 能正常产出 .lib（下文现场编译）。
# 所以优先用 zig dlltool，其次用已有 shim，最后才退回 rustup 的那份。
$binShim = Join-Path $root 'target\.ccshim'
New-Item -ItemType Directory -Force -Path $binShim | Out-Null

$zigDlltool = $null
if ($zig) {
    $probeDef = Join-Path $binShim 'probe.def'
    Set-Content -Path $probeDef -Encoding ascii -Value "LIBRARY kernel32.dll`r`nEXPORTS`r`nCloseHandle"
    $probeLib = Join-Path $binShim 'probe.lib'
    & $zig dlltool -d $probeDef -D kernel32.dll -l $probeLib -m i386:x86-64 -f --64 --no-leading-underscore 2>$null
    if ($LASTEXITCODE -eq 0 -and (Test-Path $probeLib) -and (Get-Item $probeLib).Length -gt 0) {
        $zigDlltool = $zig
        Write-Host "[build] dlltool: zig dlltool" -ForegroundColor DarkGray
    }
}

if ($zigDlltool) {
    # rustc 按**文件名**找 dlltool，必须是真 exe（.cmd 不会被当作 exe 执行）。
    # 已有现成转发 shim 就直接用；没有就现场编译一个（无第三方依赖）。
    $shimExe = Join-Path $binShim 'dlltool.exe'
    $ready = Join-Path $binShim 'dlltool.ok'
    $needBuild = $true
    if (Test-Path $ready) {
        $stamp = (Get-Content $ready -Raw).Trim()
        if ($stamp -eq $zigDlltool -and (Test-Path $shimExe)) { $needBuild = $false }
    }
    if ($needBuild) {
        $known = Find-File @("$env:LOCALAPPDATA\rust-bootstrap\dlltool.exe")
        if ($known) {
            Copy-Item $known $shimExe -Force
        } else {
            $rs = Join-Path $binShim 'dlltool_shim.rs'
            $escaped = $zigDlltool.Replace('\', '\\')
            @(
                'use std::process::{exit, Command};'
                'fn main() {'
                '    let args: Vec<String> = std::env::args().skip(1).collect();'
                "    let zig = r""$escaped"";"
                '    match Command::new(zig).arg("dlltool").args(&args).status() {'
                '        Ok(s) => exit(s.code().unwrap_or(1)),'
                '        Err(e) => { eprintln!("dlltool-shim: {e}"); exit(127) }'
                '    }'
                '}'
            ) | Set-Content -Path $rs -Encoding utf8
            & $rustc -O -o $shimExe $rs
            if ($LASTEXITCODE -ne 0) { throw "编译 dlltool 转发 shim 失败" }
        }
        Set-Content -Path $ready -Value $zigDlltool -Encoding utf8
    }
    Write-Host "[build] dlltool shim: $shimExe" -ForegroundColor DarkGray
} else {
    $tc = Join-Path $env:USERPROFILE '.rustup\toolchains\stable-x86_64-pc-windows-gnu'
    $scBin = Join-Path $tc 'lib\rustlib\x86_64-pc-windows-gnu\bin\self-contained'
    if (Test-Path (Join-Path $scBin 'dlltool.exe')) {
        Copy-Item (Join-Path $scBin 'dlltool.exe') $binShim -Force
        Write-Warning "[build] 退回 rustup 自带 dlltool（本机可能报 CreateProcess）"
    }
}
$env:PATH = "$binShim;$env:PATH"

# --- 编译 ---
$cargoArgs = @('build')
if (-not $Debug) { $cargoArgs += '--release' }
if ($Clean) { & $cargo clean }

Write-Host "[build] cargo $($cargoArgs -join ' ')" -ForegroundColor Cyan
$sw = [Diagnostics.Stopwatch]::StartNew()
& $cargo @cargoArgs
if ($LASTEXITCODE -ne 0) { throw "构建失败 (exit $LASTEXITCODE)" }
$sw.Stop()

$sub = if ($Debug) { 'debug' } else { 'release' }
$exe = Join-Path $root "target\$sub\di-codex.exe"
if (-not (Test-Path $exe)) { throw "未找到产物: $exe" }

# --- 组装可分发目录 ---
$dist = Join-Path $root 'dist'
New-Item -ItemType Directory -Force -Path (Join-Path $dist 'data') | Out-Null
Copy-Item $exe $dist -Force

$size = [math]::Round((Get-Item (Join-Path $dist 'di-codex.exe')).Length / 1MB, 2)
Write-Host ""
Write-Host "[build] 完成，耗时 $([math]::Round($sw.Elapsed.TotalSeconds,1))s" -ForegroundColor Green
Write-Host "[build] 可执行: dist\di-codex.exe ($size MB)" -ForegroundColor Green
Write-Host "[build] 数据库首次运行时生成于 dist\data\codex.db" -ForegroundColor DarkGray
