# Treasure Map for worldsmith by worldsmithh. See NOTICE.md.
[CmdletBinding()]
param([string]$CatalogDirectory)

$ErrorActionPreference = 'Stop'
$priorCore = $env:WORLDSMITH_CORE
$priorData = $env:WORLDSMITH_DATA
$catalog = if ($CatalogDirectory) { (Resolve-Path -LiteralPath $CatalogDirectory).Path }

Push-Location -LiteralPath $PSScriptRoot
try {
    node treasure-map-data/import-collectible-cards.mjs
    if ($LASTEXITCODE) { throw 'Card catalog generation failed.' }
    node treasure-map-data/import-extra-collectibles.mjs
    if ($LASTEXITCODE) { throw 'Extra catalog generation failed.' }

    $target = Join-Path $PSScriptRoot 'target\addon'
    $coreArgs = @('build', '--release', '--locked', '--target-dir', $target, '-p', 'worldsmith-core')
    if ($catalog) {
        $env:WORLDSMITH_DATA = $catalog
        $coreArgs += '--features', 'embed'
    }
    cargo @coreArgs
    if ($LASTEXITCODE) { throw 'World Smith core build failed.' }

    $env:WORLDSMITH_CORE = Join-Path $target 'release\worldsmith_core.dll'
    cargo build --release --locked --target-dir $target -p worldsmith --features embed
    if ($LASTEXITCODE) { throw 'World Smith loader build failed.' }

    $package = Join-Path $PSScriptRoot 'dist\worldsmith-treasure-map'
    $packageData = Join-Path $package 'catalogs'
    New-Item -ItemType Directory -Path $packageData -Force | Out-Null
    Copy-Item -LiteralPath (Join-Path $target 'release\worldsmith.dll') -Destination $package -Force
    Copy-Item -LiteralPath 'Install.ps1', 'README.md', 'NOTICE.md', 'LICENSE' -Destination $package -Force
    $sourceCredits = Join-Path $package 'treasure-map-data'
    New-Item -ItemType Directory -Path $sourceCredits -Force | Out-Null
    Copy-Item -LiteralPath 'treasure-map-data/README.md' -Destination $sourceCredits -Force
    foreach ($name in 'collectible-cards.tsv', 'collectible-cards-locales.tsv', 'collectibles-literature.tsv', 'collectibles-waink.tsv') {
        Copy-Item -LiteralPath (Join-Path 'treasure-map-data' $name) -Destination $packageData -Force
    }
    Write-Host "Installable addon: $package"
} finally {
    $env:WORLDSMITH_CORE = $priorCore
    $env:WORLDSMITH_DATA = $priorData
    Pop-Location
}

