# 自动补齐 cargo 缺失的 crate（用 curl 走 rsproxy，绕开 cargo 内置 TLS 问题）
$ErrorActionPreference = 'Continue'
$cache = "$env:USERPROFILE\.cargo\registry\cache\index.crates.io-1949cf8c6b5b557f"
$proj = 'D:\work\ai\deepseek\workspace\游戏\di-codex'
Set-Location $proj

$env:PATH = "D:\work\ai\deepseek\workspace\游戏\di-codex\target\.ccshim;C:\Users\Administrator\.cargo\bin;$env:PATH"
$env:CC = 'D:\work\ai\deepseek\workspace\游戏\di-codex\target\.ccshim\gcc.exe'
$env:CC_x86_64_pc_windows_gnu = $env:CC

$max = 25
for ($i = 1; $i -le $max; $i++) {
    Write-Host "[$i] 构建中..." -ForegroundColor Cyan
    $out = & 'C:\Users\Administrator\.cargo\bin\cargo.exe' build --release --offline 2>&1
    $line = $out | Select-String -Pattern 'failed to download `([^`]+)`' | Select-Object -First 1
    if (-not $line) {
        $ok = $out | Select-String -Pattern 'Finished'
        if ($ok) { Write-Host "✅ 构建成功" -ForegroundColor Green }
        else { Write-Host "❌ 非缺包错误:" -ForegroundColor Red; $out | Select-String -Pattern 'error' | Select-Object -First 5 }
        break
    }
    $spec = $line.Matches[0].Groups[1].Value
    # 形如 "glow v0.16.0"
    $parts = $spec -split ' v'
    $name = $parts[0]; $ver = $parts[1]
    Write-Host "  缺: $name $ver" -ForegroundColor Yellow
    $url = "https://rsproxy.cn/api/v1/crates/$name/$ver/download"
    $dst = Join-Path $cache "$name-$ver.crate"
    if (Test-Path $dst) { Write-Host "  已存在，跳过" -ForegroundColor DarkGray; continue }
    $r = & curl.exe -sSL -m 180 -o $dst -w "%{http_code}" $url 2>&1
    if ($r -eq '200' -and (Test-Path $dst)) {
        Write-Host "  下载成功 $((Get-Item $dst).Length) B" -ForegroundColor Green
    } else {
        Write-Host "  下载失败 http=$r" -ForegroundColor Red
        if (Test-Path $dst) { Remove-Item $dst -Force }
        break
    }
}
