$ErrorActionPreference = 'Stop'
$projectDirectory = Split-Path -Parent $PSScriptRoot
$cargoExecutable = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path -LiteralPath $cargoExecutable)) { $cargoExecutable = 'cargo' }
Push-Location $projectDirectory
try {
    & $cargoExecutable build --release --locked --manifest-path src-tauri/Cargo.toml
    if ($LASTEXITCODE -ne 0) { throw 'Rust 编译失败' }
    New-Item -ItemType Directory -Path dist -Force | Out-Null
    $version = (Get-Content -LiteralPath src-tauri/tauri.conf.json -Raw | ConvertFrom-Json).version
    $outputFile = Join-Path $projectDirectory "dist\LuckySpin-Rust-$version-Windows.exe"
    Copy-Item -LiteralPath src-tauri/target/release/lucky-spin-rust.exe -Destination $outputFile -Force
    Write-Output "已生成 $outputFile"
} finally { Pop-Location }
