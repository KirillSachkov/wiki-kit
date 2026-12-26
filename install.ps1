# Installs or updates wiki-kit on Windows. Bases and settings stay.
#   irm https://raw.githubusercontent.com/KirillSachkov/wiki-kit/main/install.ps1 | iex
# Remove everything again: wiki-kit uninstall
$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
if ($env:OS -ne 'Windows_NT') { throw 'On Linux and macOS run install.sh.' }
$from = if ($env:WIKI_KIT_RELEASES) { $env:WIKI_KIT_RELEASES } else { 'https://github.com/KirillSachkov/wiki-kit/releases/latest/download' }
$arch = if ("$env:PROCESSOR_ARCHITEW6432$env:PROCESSOR_ARCHITECTURE" -like '*ARM64*') { 'arm64' } else { 'x64' }
$file = "wiki-kit-windows-$arch.zip"
$work = Join-Path ([IO.Path]::GetTempPath()) ('wiki-kit-' + [guid]::NewGuid())
New-Item -ItemType Directory -Path $work | Out-Null
try {
    Write-Host "Downloading $from/$file"
    Invoke-WebRequest -UseBasicParsing -Uri "$from/$file" -OutFile "$work\$file"
    Invoke-WebRequest -UseBasicParsing -Uri "$from/SHA256SUMS" -OutFile "$work\SHA256SUMS"
    $line = Get-Content "$work\SHA256SUMS" | Where-Object { $_ -like "* $file" -or $_ -like "* ``*$file" }
    if (!$line) { throw "SHA256SUMS doesn't name $file" }
    if (($line -split ' ')[0] -ne (Get-FileHash -LiteralPath "$work\$file" -Algorithm SHA256).Hash) { throw "The checksum of $file is wrong, nothing is installed" }
    Expand-Archive -LiteralPath "$work\$file" -DestinationPath $work
    & "$work\wiki-kit\wiki-kit.exe" setup
    if ($LASTEXITCODE) { throw 'wiki-kit setup failed' }
    # So that new terminals find it by name.
    $home_ = Join-Path $env:LOCALAPPDATA 'Programs\wiki-kit'
    $path = [Environment]::GetEnvironmentVariable('Path', 'User')
    if (($path -split ';') -notcontains $home_) { [Environment]::SetEnvironmentVariable('Path', (@($path, $home_) -ne '' -join ';'), 'User') }
} finally { Remove-Item -LiteralPath $work -Recurse -Force }
