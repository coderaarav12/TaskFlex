param([string]$Destination = "$PSScriptRoot\out", [switch]$SkipRust, [string]$RuntimePath)
$ErrorActionPreference = 'Stop'
$oldPath = $env:Path
$oldToolchain = $env:RUSTUP_TOOLCHAIN
Push-Location $PSScriptRoot
try {
    if (Test-Path 'C:\msys64\ucrt64\bin\gcc.exe') {
        $env:Path = 'C:\msys64\ucrt64\bin;' + $oldPath
        if (rustup toolchain list | Select-String 'stable-x86_64-pc-windows-gnu') {
            $env:RUSTUP_TOOLCHAIN = 'stable-x86_64-pc-windows-gnu'
        }
    }
    if (!$SkipRust) {
        cargo build --locked --profile fast -p taskflex-shell
        if ($LASTEXITCODE) { throw 'Rust shell build failed' }
    }
    $dest = (New-Item -ItemType Directory -Path $Destination -Force).FullName
    $widgetDir = (New-Item -ItemType Directory -Path "$dest\widgets" -Force).FullName
    & .\settings\build.ps1 -Output "$dest\TaskFlex.Settings.exe"
    foreach($file in 'catalog.txt','fields.json','feeds.py','profiles.py','google_login.py','tokens.py','hardware.py','provider.py','THIRD-PARTY-NOTICES.txt','LICENSE.txt') {
        Copy-Item -LiteralPath "widgets\$file" -Destination $widgetDir
    }
    & robocopy.exe widgets\packages "$widgetDir\packages" /E /XD __pycache__ bin /XF *.pyc /R:1 /W:1 /NFL /NDL /NJH /NJS /NP | Out-Null
    if($LASTEXITCODE -ge 8){ throw 'Unable to copy Python dependencies' }
    $global:LASTEXITCODE = 0
    if ($RuntimePath) {
        $runtime = (Resolve-Path -LiteralPath $RuntimePath).Path
        foreach ($part in 'python.exe','python314._pth','python314.zip','LICENSE.txt') {
            if (!(Test-Path -LiteralPath (Join-Path $runtime $part) -PathType Leaf)) {throw "Incomplete embedded runtime. Missing $part"}
        }
        & robocopy.exe $runtime "$widgetDir\runtime" /E /XD __pycache__ bin /XF *.pyc *.lnk /R:1 /W:1 /NFL /NDL /NJH /NJS /NP | Out-Null
        if($LASTEXITCODE -ge 8){throw 'Unable to copy widget runtime'}
        & "$widgetDir\runtime\python.exe" -B -c 'import requests, sqlite3, win32crypt, google_auth_oauthlib, cryptography, ssl, tokens, hardware, provider'
        if($LASTEXITCODE){throw 'Embedded runtime import check failed'}

    }
    Copy-Item -LiteralPath licenses -Destination $dest -Recurse -Force
    foreach ($component in 'compose','motion','shapes') {
        $path = (New-Item -ItemType Directory -Force -Path "$dest\licenses\$component").FullName
        Copy-Item -LiteralPath "crates\$component\LICENSE-APACHE","crates\$component\LICENSE-MIT" -Destination $path
    }
    if (Test-Path README.md) {Copy-Item -LiteralPath README.md -Destination $dest}
    Copy-Item -LiteralPath 'target\fast\TaskFlex.exe','LICENSE','NOTICE.txt' -Destination $dest
    Write-Output "$dest\TaskFlex.exe"
} finally {
    Pop-Location
    $env:Path = $oldPath
    $env:RUSTUP_TOOLCHAIN = $oldToolchain
}
