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
$rustc0 = Join-Path $cargoBin 'rustc.exe'

# --- 定位 C 编译器（rusqlite bundled 需要）---
$zig = Find-File @(
    "D:\work\rust\zig\zig-x86_64-windows-0.17.1\zig.exe",
    "D:\work\rust\zig\zig-windows-x86_64-0.14.1\zig.exe",
    "$env:USERPROFILE\zig\zig.exe"
)

if ($zig) {
    Write-Host "[build] C 编译器: $zig (zig cc)" -ForegroundColor DarkGray
    # cc-rs 会按 GCC 习惯传 --target=<Rust 三元组>，zig 不认；用 wrapper 映射。
    $shimDir = Join-Path $root 'target\.ccshim'
    New-Item -ItemType Directory -Force -Path $shimDir | Out-Null
    $ccShim = Join-Path $shimDir 'gcc.exe'
    if (-not (Test-Path $ccShim)) {
        $ccSrc = Join-Path $root 'tools\cc-shim.rs'
        if ([bool]$rustc0 -and (Test-Path $rustc0) -and (Test-Path $ccSrc)) {
            Write-Host "[build] 编译 cc 包装器" -ForegroundColor DarkGray
            & $rustc0 --edition 2021 -O -C linker=rust-lld -o $ccShim $ccSrc
        }
    }
    if (Test-Path $ccShim) {
        $env:CC = $ccShim
        $env:CC_x86_64_pc_windows_gnu = $ccShim
        $env:PATH = "$shimDir;$env:PATH"
        Write-Host "[build] cc 包装器: $ccShim" -ForegroundColor DarkGray
    } else {
        Write-Warning "[build] cc 包装器编译失败"
    }

    # 静态库打包器：cc-rs 找 ar，用 zig ar 转发
    $arShim = Join-Path $shimDir 'ar.exe'
    if (-not (Test-Path $arShim)) {
        $arSrc = Join-Path $root 'tools\ar-shim.rs'
        if ([bool]$rustc0 -and (Test-Path $rustc0) -and (Test-Path $arSrc)) {
            Write-Host "[build] 编译 ar 包装器" -ForegroundColor DarkGray
            & $rustc0 --edition 2021 -O -C linker=rust-lld -o $arShim $arSrc
        }
    }
    if (Test-Path $arShim) {
        $env:AR = $arShim
        $env:AR_x86_64_pc_windows_gnu = $arShim
        Write-Host "[build] ar 包装器: $arShim" -ForegroundColor DarkGray
    }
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
# rustc 在 Windows GNU 目标下要用 dlltool 生成导入库。rustup 自带的
# mingw dlltool 依赖 GNU as，本机没有；改用 zig 内置的 llvm-dlltool，
# 由 tools 目录里的小 wrapper 转发（构建期自动编译，产物随项目走）。
$binShim = Join-Path $root 'target\.ccshim'
New-Item -ItemType Directory -Force -Path $binShim | Out-Null
$dlltoolShim = Join-Path $binShim 'dlltool.exe'
if (-not (Test-Path $dlltoolShim)) {
    $rustc = Join-Path (Split-Path $cargo) 'rustc.exe'
    $src = Join-Path $root 'tools\dlltool-shim.rs'
    if ((Test-Path $rustc) -and (Test-Path $src)) {
        Write-Host "[build] 编译 dlltool 包装器" -ForegroundColor DarkGray
        & $rustc --edition 2021 -O -C linker=rust-lld -o $dlltoolShim $src
    }
}
if (Test-Path $dlltoolShim) {
    $env:PATH = "$binShim;$env:PATH"
    Write-Host "[build] dlltool: $dlltoolShim" -ForegroundColor DarkGray
} else {
    Write-Warning "[build] 无法准备 dlltool，构建可能失败"
}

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

# 图标/种子必须跟着 exe 一起同步：`dist\assets` 里的旧快照不会自动更新，
# 而程序只在 exe 同级找资源，于是新抽的图会被静默忽略、卡片退化成占位符。
$srcAssets = Join-Path $root 'assets'
if (Test-Path $srcAssets) {
    $dstAssets = Join-Path $dist 'assets'
    New-Item -ItemType Directory -Force -Path $dstAssets | Out-Null
    # /MIR 会连带镜像外部脚本的临时目录（assets\cbg 有 200+MB），必须排除
    robocopy $srcAssets $dstAssets /MIR /XD (Join-Path $srcAssets 'cbg') /NFL /NDL /NJH /NJS /NP | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "复制 assets 失败 (robocopy exit $LASTEXITCODE)" }
    $n = (Get-ChildItem $dstAssets -Recurse -File | Measure-Object).Count
    Write-Host "[build] 图标已同步: dist\assets ($n 个文件)" -ForegroundColor DarkGray
}
$srcSeed = Join-Path $root 'data\seed.json'
if (Test-Path $srcSeed) {
    Copy-Item $srcSeed (Join-Path $dist 'data\seed.json') -Force
}

$size = [math]::Round((Get-Item (Join-Path $dist 'di-codex.exe')).Length / 1MB, 2)
Write-Host ""
Write-Host "[build] 完成，耗时 $([math]::Round($sw.Elapsed.TotalSeconds,1))s" -ForegroundColor Green
Write-Host "[build] 可执行: dist\di-codex.exe ($size MB)" -ForegroundColor Green
Write-Host "[build] 数据库首次运行时生成于 dist\data\codex.db" -ForegroundColor DarkGray
