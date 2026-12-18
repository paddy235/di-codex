# 无管理员权限自举 Rust 工具链（便携 MinGW-w64 + GNU toolchain）
# 产物：$RUST_BOOTSTRAP_DIR\mingw64  /  %USERPROFILE%\.cargo
#   默认目录：%LOCALAPPDATA%\rust-bootstrap
#   可用环境变量 RUST_BOOTSTRAP_DIR 覆盖（指向已有的工具链目录）
$ErrorActionPreference = 'Continue'
$bootstrapDir = if ($env:RUST_BOOTSTRAP_DIR) { $env:RUST_BOOTSTRAP_DIR }
                else { Join-Path $env:LOCALAPPDATA 'rust-bootstrap' }
$log = Join-Path $bootstrapDir 'bootstrap.log'
New-Item -ItemType Directory -Force -Path $bootstrapDir | Out-Null
function Log($m) { $t = Get-Date -Format 'HH:mm:ss'; "$t $m" | Tee-Object -FilePath $log -Append }
Log "=== bootstrap start ==="

# 代理默认留空（直连）；国内网络可设 HTTPS_PROXY=socks5h://127.0.0.1:1080
$proxy = if ($env:HTTPS_PROXY) { $env:HTTPS_PROXY } else { $env:HTTP_PROXY }
$mingwDir = Join-Path $bootstrapDir 'mingw64'

function Get-File($url, $out, $useProxy) {
    $args = @('-fL', '--retry', '3', '--connect-timeout', '20', '-o', $out, $url)
    if ($useProxy) { $args = @('--proxy', $proxy) + $args }
    Log "GET $url"
    $p = Start-Process -FilePath "curl.exe" -ArgumentList $args -NoNewWindow -Wait -PassThru
    $sz = if (Test-Path $out) { (Get-Item $out).Length } else { 0 }
    Log "  -> exit=$($p.ExitCode) size=$sz"
    return ($p.ExitCode -eq 0 -and $sz -gt 0)
}

if (-not (Test-Path "$mingwDir\bin\gcc.exe")) {
    Log "--- fetching mingw-w64 (winlibs) ---"
    $api = "https://api.github.com/repos/brechtsanders/winlibs_mingw/releases/latest"
    $json = & curl.exe -s --proxy $proxy --connect-timeout 20 $api
    $rel = $json | ConvertFrom-Json
    Log "release: $($rel.tag_name)"
    $asset = $rel.assets | Where-Object { $_.name -match 'x86_64.*posix.*seh.*ucrt.*\.zip$' } | Select-Object -First 1
    if (-not $asset) { $asset = $rel.assets | Where-Object { $_.name -match '\.zip$' -and $_.name -match 'x86_64' } | Select-Object -First 1 }
    if ($asset) {
        Log "asset: $($asset.name) ($([math]::Round($asset.size/1MB,1)) MB)"
        $zip = "$(Join-Path $bootstrapDir 'mingw.zip')"
        if (Get-File $asset.browser_download_url $zip $true) {
            Log "extracting..."
            Expand-Archive -Path $zip -DestinationPath "$(Join-Path $bootstrapDir 'mingw-extract')" -Force
            $inner = Get-ChildItem "$(Join-Path $bootstrapDir 'mingw-extract')" -Directory | Select-Object -First 1
            if ($inner -and (Test-Path "$($inner.FullName)\bin\gcc.exe")) {
                Move-Item $inner.FullName $mingwDir -Force
                Log "mingw installed: $mingwDir"
            } else { Log "ERROR: unexpected mingw layout" }
            Remove-Item $zip, "$(Join-Path $bootstrapDir 'mingw-extract')" -Recurse -Force -ErrorAction SilentlyContinue
        }
    } else { Log "ERROR: no mingw zip asset found" }
} else { Log "mingw already present" }

if (-not (Test-Path "$env:USERPROFILE\.cargo\bin\rustup.exe")) {
    Log "--- fetching rustup-init (tuna mirror) ---"
    $env:RUSTUP_DIST_SERVER = "https://mirrors.tuna.tsinghua.edu.cn/rustup"
    $env:RUSTUP_UPDATE_ROOT = "https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup"
    $init = "$(Join-Path $bootstrapDir 'rustup-init.exe')"
    if (Get-File "https://mirrors.tuna.tsinghua.edu.cn/rustup/rustup/dist/x86_64-pc-windows-gnu/rustup-init.exe" $init $false) {
        Log "installing rust (gnu toolchain, minimal)..."
        $env:CARGO_HOME = "$env:USERPROFILE\.cargo"
        $env:RUSTUP_HOME = "$env:USERPROFILE\.rustup"
        $p = Start-Process -FilePath $init -ArgumentList @(
            '-y','--no-modify-path','--profile','minimal',
            '--default-host','x86_64-pc-windows-gnu',
            '--default-toolchain','stable'
        ) -NoNewWindow -Wait -PassThru
        Log "rustup-init exit=$($p.ExitCode)"
    }
} else { Log "rustup already present" }

# crates.io 走清华镜像
$cfg = "$env:USERPROFILE\.cargo\config.toml"
New-Item -ItemType Directory -Force -Path (Split-Path $cfg) | Out-Null
@'
[source.crates-io]
replace-with = "tuna"

[source.tuna]
registry = "sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/"

[registries.tuna]
index = "sparse+https://mirrors.tuna.tsinghua.edu.cn/crates.io-index/"

[net]
retry = 5
git-fetch-with-cli = true
'@ | Set-Content -Path $cfg -Encoding utf8
Log "cargo config written: $cfg"

# 让 GNU toolchain 找到 gcc
@'
[target.x86_64-pc-windows-gnu]
linker = "D:/work/rust/mingw64/bin/gcc.exe"
ar = "D:/work/rust/mingw64/bin/ar.exe"
rustflags = ["-C", "target-feature=+crt-static"]
'@ | Set-Content -Path "$env:USERPROFILE\.cargo\config.toml" -Encoding utf8 -Append
Log "linker config appended"

$env:PATH = "$mingwDir\bin;$env:USERPROFILE\.cargo\bin;$env:PATH"
Log "--- verify ---"
Log (& "$mingwDir\bin\gcc.exe" --version 2>&1 | Select-Object -First 1)
Log (& "$env:USERPROFILE\.cargo\bin\rustc.exe" -V 2>&1)
Log (& "$env:USERPROFILE\.cargo\bin\cargo.exe" -V 2>&1)
Log "=== bootstrap done ==="
