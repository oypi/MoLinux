param(
    [string]$IsoPath = "$PSScriptRoot\..\release_artifacts\Molinux_7.0_Cervantes_Edu_amd64.iso",
    [string]$OutDir = "$PSScriptRoot\..\scratch\new_screens"
)

$IsoPath = [System.IO.Path]::GetFullPath($IsoPath)
New-Item -ItemType Directory -Force -Path $OutDir | Out-Null
Get-ChildItem -Path $OutDir -Filter "*.ppm" -ErrorAction SilentlyContinue | Remove-Item -Force
Get-ChildItem -Path $OutDir -Filter "*.png" -ErrorAction SilentlyContinue | Remove-Item -Force
$qemu = "C:\Program Files\qemu\qemu-system-x86_64.exe"
$serialLog = Join-Path $OutDir "serial.log"

$args = @(
    "-machine", "pc,accel=whpx",
    "-cpu", "host",
    "-m", "4096",
    "-smp", "4",
    "-vga", "std",
    "-display", "none",
    "-cdrom", $IsoPath,
    "-boot", "d",
    "-netdev", "user,id=n1",
    "-device", "e1000,netdev=n1",
    "-serial", "file:$serialLog",
    "-monitor", "tcp:127.0.0.1:4455,server,nowait"
)

Write-Host "Starting QEMU with $IsoPath ..."
$proc = Start-Process -FilePath $qemu -ArgumentList $args -PassThru

function Send-Mon([string]$cmd) {
    $c = New-Object System.Net.Sockets.TcpClient("127.0.0.1", 4455)
    $s = $c.GetStream()
    $w = New-Object System.IO.StreamWriter($s)
    Start-Sleep -Milliseconds 120
    $w.WriteLine($cmd)
    $w.Flush()
    Start-Sleep -Milliseconds 250
    $c.Close()
}

function Send-Text([string]$txt) {
    foreach ($ch in $txt.ToCharArray()) {
        $k = switch ($ch) {
            ' ' { 'spc' }
            '-' { 'slash' }
            '_' { 'shift-slash' }
            '.' { 'dot' }
            ';' { 'semicolon' }
            default { "$ch" }
        }
        Send-Mon "sendkey $k"
    }
}

try {
    Start-Sleep -Seconds 3
    Send-Mon ("screendump " + ($OutDir -replace '\\', '/') + "/01_grub.ppm")
    Send-Mon "sendkey ret"

    Start-Sleep -Seconds 12
    Send-Mon ("screendump " + ($OutDir -replace '\\', '/') + "/02_plymouth.ppm")

    Start-Sleep -Seconds 45
    Send-Mon ("screendump " + ($OutDir -replace '\\', '/') + "/03_desktop_welcome.ppm")

    Start-Sleep -Seconds 6
    # Open GNOME App Grid (Super+A)
    Send-Mon "sendkey meta_l-a"
    Start-Sleep -Seconds 3
    Send-Mon ("screendump " + ($OutDir -replace '\\', '/') + "/04_apps_grid.ppm")
    Send-Mon "sendkey esc"
    Start-Sleep -Seconds 1
    Send-Mon "sendkey esc"
    Start-Sleep -Seconds 2

    # Launch Ptyxis terminal cleanly and run fastfetch to verify proto_b + OS: Molinux 7.0
    Send-Mon "sendkey alt-f2"
    Start-Sleep -Seconds 2
    Send-Text "ptyxis"
    Start-Sleep -Milliseconds 400
    Send-Mon "sendkey ret"
    Start-Sleep -Seconds 4
    Send-Text "fastfetch"
    Start-Sleep -Milliseconds 300
    Send-Mon "sendkey ret"
    Start-Sleep -Seconds 3
    Send-Mon ("screendump " + ($OutDir -replace '\\', '/') + "/05a_fastfetch.ppm")
    Send-Mon "sendkey alt-f4"
    Start-Sleep -Seconds 2

    # Launch molinux-fleet (Libadwaita)
    Send-Mon "sendkey alt-f2"
    Start-Sleep -Seconds 2
    Send-Text "molinux-fleet"
    Start-Sleep -Milliseconds 500
    Send-Mon "sendkey ret"
    Start-Sleep -Seconds 5
    Send-Mon ("screendump " + ($OutDir -replace '\\', '/') + "/05_molinux_fleet.ppm")

    # Logout to verify GDM3 Greeter contrast & wallpaper
    Send-Mon "sendkey alt-f2"
    Start-Sleep -Seconds 2
    Send-Text "gnome-session-quit --logout --no-prompt"
    Start-Sleep -Milliseconds 500
    Send-Mon "sendkey ret"
    Start-Sleep -Seconds 10
    Send-Mon ("screendump " + ($OutDir -replace '\\', '/') + "/06_gdm_greeter.ppm")
} finally {
    if ($proc -and !$proc.HasExited) {
        Stop-Process -Id $proc.Id -Force
    }
}

wsl -d Ubuntu-26.04 -e python3 -c "from pathlib import Path; from PIL import Image; p=Path('$($OutDir -replace '\\','/')'.replace('c:','/mnt/c').replace('C:','/mnt/c')); [Image.open(f).save(f.with_suffix('.png')) for f in sorted(p.glob('*.ppm'))]; print('Converted PNGs:', len(list(p.glob('*.png'))))"
