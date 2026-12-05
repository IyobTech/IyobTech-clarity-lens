$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$root = Split-Path -Parent $PSScriptRoot
$iconDir = Join-Path $root "apps/desktop/src-tauri/icons"
New-Item -ItemType Directory -Force -Path $iconDir | Out-Null
$pngStream = [System.IO.MemoryStream]::new()
$bitmap = [System.Drawing.Bitmap]::new(256, 256)
$graphics = [System.Drawing.Graphics]::FromImage($bitmap)
$graphics.SmoothingMode = [System.Drawing.Drawing2D.SmoothingMode]::AntiAlias
$graphics.Clear([System.Drawing.Color]::Transparent)

$background = [System.Drawing.SolidBrush]::new([System.Drawing.Color]::FromArgb(15, 27, 43))
$accent = [System.Drawing.Pen]::new([System.Drawing.Color]::FromArgb(105, 231, 223), 17)
$accent.StartCap = [System.Drawing.Drawing2D.LineCap]::Round
$accent.EndCap = [System.Drawing.Drawing2D.LineCap]::Round
$graphics.FillRoundedRectangle = $null
$graphics.FillEllipse($background, 12, 12, 232, 232)
$graphics.DrawEllipse($accent, 48, 42, 120, 120)
$graphics.DrawLine($accent, 151, 151, 207, 207)
$bitmap.Save($pngStream, [System.Drawing.Imaging.ImageFormat]::Png)

$pngBytes = $pngStream.ToArray()
$icoStream = [System.IO.MemoryStream]::new()
$writer = [System.IO.BinaryWriter]::new($icoStream)
$writer.Write([UInt16]0)
$writer.Write([UInt16]1)
$writer.Write([UInt16]1)
$writer.Write([Byte]0)
$writer.Write([Byte]0)
$writer.Write([Byte]0)
$writer.Write([Byte]0)
$writer.Write([UInt16]1)
$writer.Write([UInt16]32)
$writer.Write([UInt32]$pngBytes.Length)
$writer.Write([UInt32]22)
$writer.Write($pngBytes)
$writer.Flush()

[System.IO.File]::WriteAllBytes((Join-Path $iconDir "icon.ico"), $icoStream.ToArray())
$writer.Dispose()
$icoStream.Dispose()
$pngStream.Dispose()
$graphics.Dispose()
$bitmap.Dispose()
$accent.Dispose()
$background.Dispose()
Write-Host "Generated apps/desktop/src-tauri/icons/icon.ico"
