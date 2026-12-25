# GUI screenshot helper (k245 / k249 verification)
# Usage: .\tools\shot.ps1 -ArgLine "--assets=login" -Out "shots\x.png" [-Wait 8]
# 用 PrintWindow(PW_RENDERFULLCONTENT) 抓本进程窗口，即使被别的窗口盖住也能抓到。
param(
    [string]$ArgLine = "",
    [string]$Out = "shots\shot.png",
    [int]$Wait = 8
)

Add-Type -AssemblyName System.Drawing

$src = @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public class Win {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern int GetWindowTextLength(IntPtr h);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr h, int cmd);
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
  [StructLayout(LayoutKind.Sequential)] public struct RECT { public int Left, Top, Right, Bottom; }
  public const uint PW_RENDERFULLCONTENT = 0x00000002;

  public static IntPtr FindByPid(uint pid) {
    IntPtr found = IntPtr.Zero;
    EnumWindows(delegate(IntPtr h, IntPtr l) {
      uint p; GetWindowThreadProcessId(h, out p);
      if (p == pid && IsWindowVisible(h)) {
        int n = GetWindowTextLength(h);
        if (n > 0) { found = h; return false; }
      }
      return true;
    }, IntPtr.Zero);
    return found;
  }
}
'@
Add-Type -TypeDefinition $src

$exe = (Resolve-Path (Join-Path $PSScriptRoot "..\target\release\di-codex.exe")).Path
if ($ArgLine -ne "") {
    $p = Start-Process -FilePath $exe -ArgumentList $ArgLine -PassThru
} else {
    $p = Start-Process -FilePath $exe -PassThru
}
Write-Output "pid=$($p.Id)"
Start-Sleep -Seconds $Wait

$h = [IntPtr]::Zero
for ($i = 0; $i -lt 30 -and $h -eq [IntPtr]::Zero; $i++) {
    $h = [Win]::FindByPid([uint32]$p.Id)
    if ($h -eq [IntPtr]::Zero) { Start-Sleep -Milliseconds 500 }
}
if ($h -eq [IntPtr]::Zero) { Write-Output "NO_WINDOW"; exit 1 }

[Win]::ShowWindow($h, 9) | Out-Null   # SW_RESTORE
[Win]::BringWindowToTop($h) | Out-Null
[Win]::SetForegroundWindow($h) | Out-Null
Start-Sleep -Milliseconds 1200

$r = New-Object Win+RECT
[Win]::GetWindowRect($h, [ref]$r) | Out-Null
$w = $r.Right - $r.Left
$hh = $r.Bottom - $r.Top
Write-Output "rect=$($r.Left),$($r.Top) ${w}x${hh}"

$bmp = New-Object System.Drawing.Bitmap($w, $hh)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
$ok = [Win]::PrintWindow($h, $hdc, [Win]::PW_RENDERFULLCONTENT)
$g.ReleaseHdc($hdc)
Write-Output "printwindow=$ok"

# 若 PrintWindow 交回全黑，用屏幕拷贝兜底（会把前台窗口拍到，所以先置前）。
$allBlack = $true
for ($x = 0; $x -lt $w; $x += 40) {
    for ($y = 0; $y -lt $hh; $y += 40) {
        $c = $bmp.GetPixel($x, $y)
        if ($c.R -ne 0 -or $c.G -ne 0 -or $c.B -ne 0) { $allBlack = $false; break }
    }
    if (-not $allBlack) { break }
}
if ($allBlack) {
    Write-Output "fallback=CopyFromScreen"
    $g2 = [System.Drawing.Graphics]::FromImage($bmp)
    $g2.CopyFromScreen($r.Left, $r.Top, 0, 0, (New-Object System.Drawing.Size($w, $hh)))
    $g2.Dispose()
}

$outPath = Join-Path $PSScriptRoot "..\$Out"
$dir = Split-Path $outPath -Parent
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
$bmp.Save($outPath, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose(); $bmp.Dispose()
Write-Output "saved=$((Resolve-Path $outPath).Path)"

# 截图后关掉进程，避免残留窗口干扰下一次截图
Stop-Process -Id $p.Id -Force -ErrorAction SilentlyContinue
