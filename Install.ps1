# Treasure Map for worldsmith by worldsmithh. See NOTICE.md.
[CmdletBinding()]
param(
    [string]$LarpRoot = (Join-Path $env:LOCALAPPDATA 'CNF-Larp-Community'),
    [string]$DataDirectory = (Join-Path $env:LOCALAPPDATA 'worldsmith')
)

$ErrorActionPreference = 'Stop'
$root = (Resolve-Path -LiteralPath $LarpRoot).Path
$executables = @((Join-Path $root 'bin\larp.exe'), (Join-Path $root 'larp.exe'))
if (!($executables | Where-Object { Test-Path -LiteralPath $_ -PathType Leaf })) {
    throw "Larp executable not found under $root. Pass the launcher folder to -LarpRoot."
}
if (Get-Process larp -ErrorAction SilentlyContinue | Where-Object { !$_.Path -or $_.Path -in $executables }) {
    throw 'Close the game before installing the addon.'
}

$mods = Join-Path $root 'mods'
$files = [ordered]@{}
foreach ($name in 'collectible-cards.tsv', 'collectible-cards-locales.tsv', 'collectibles-literature.tsv', 'collectibles-waink.tsv') {
    $files[(Join-Path $DataDirectory $name)] = Join-Path $PSScriptRoot "catalogs\$name"
}
$files[(Join-Path $mods 'worldsmith.dll')] = Join-Path $PSScriptRoot 'worldsmith.dll'
foreach ($source in $files.Values) {
    if (!(Test-Path -LiteralPath $source -PathType Leaf)) { throw 'Run the installer from the generated dist folder.' }
}

$backup = Join-Path $DataDirectory ('treasure-map-backup-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $mods, $backup -Force | Out-Null
$staged = @{}
$installed = @()
try {
    foreach ($destination in $files.Keys) {
        $staged[$destination] = $destination + '.' + [guid]::NewGuid().ToString('N') + '.staged'
        Copy-Item -LiteralPath $files[$destination] -Destination $staged[$destination]
    }
    foreach ($destination in $files.Keys) {
        $previous = Join-Path $backup ([IO.Path]::GetFileName($destination))
        if ([IO.File]::Exists($destination)) {
            [IO.File]::Replace($staged[$destination], $destination, $previous)
        } else {
            [IO.File]::Move($staged[$destination], $destination)
        }
        $installed += $destination
    }
} catch {
    foreach ($destination in $installed) {
        $previous = Join-Path $backup ([IO.Path]::GetFileName($destination))
        if ([IO.File]::Exists($previous)) {
            Copy-Item -LiteralPath $previous -Destination $destination -Force
        } else {
            Remove-Item -LiteralPath $destination
        }
    }
    throw
} finally {
    foreach ($temporary in $staged.Values) {
        if (Test-Path -LiteralPath $temporary -PathType Leaf) { Remove-Item -LiteralPath $temporary }
    }
}
Write-Host "Treasure Map installed. Previous files: $backup"

