# Installs the latest SidFix release for the current user.
# Usage: irm https://raw.githubusercontent.com/SidEra-Labs-HQ/sidfix/main/scripts/install.ps1 | iex
$ErrorActionPreference = 'Stop'

$repo = 'SidEra-Labs-HQ/sidfix'
$target = 'x86_64-pc-windows-msvc'
$dir = if ($env:SIDFIX_INSTALL_DIR) { $env:SIDFIX_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA 'Programs\sidfix' }
$url = "https://github.com/$repo/releases/latest/download/sidfix-$target.zip"
$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("sidfix-" + [guid]::NewGuid())

New-Item -ItemType Directory -Force -Path $tmp, $dir | Out-Null
try {
    Write-Host "Downloading $url"
    Invoke-WebRequest -Uri $url -OutFile (Join-Path $tmp 'sidfix.zip') -UseBasicParsing
    Expand-Archive -Path (Join-Path $tmp 'sidfix.zip') -DestinationPath $tmp -Force
    Copy-Item (Join-Path $tmp "sidfix-$target\sidfix.exe") (Join-Path $dir 'sidfix.exe') -Force
} finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}

$userPath = [Environment]::GetEnvironmentVariable('Path', 'User')
if (($userPath -split ';') -notcontains $dir) {
    [Environment]::SetEnvironmentVariable('Path', "$userPath;$dir", 'User')
    Write-Host "Added $dir to your PATH. Open a new terminal to use it."
}
Write-Host "Installed sidfix to $dir\sidfix.exe"
Write-Host "Try it:  'fatal: not a git repository' | sidfix"
