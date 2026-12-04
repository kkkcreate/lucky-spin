$ErrorActionPreference = 'Stop'
$projectDirectory = Split-Path -Parent $PSScriptRoot
$cargoExecutable = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
if (-not (Test-Path -LiteralPath $cargoExecutable)) { $cargoExecutable = 'cargo' }
$previousRustFlags = $env:RUSTFLAGS
Push-Location (Join-Path $projectDirectory 'native-compat')
try {
    # 固定兼容 Win7 的工具链并静态链接运行库，目标电脑无需安装开发环境。
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    & $cargoExecutable +1.77.2 build --release --locked --target i686-pc-windows-msvc
    if ($LASTEXITCODE -ne 0) { throw '原生兼容版编译失败' }
    $outputDirectory = Join-Path $projectDirectory 'dist'
    New-Item -ItemType Directory -Path $outputDirectory -Force | Out-Null
    $outputFile = Join-Path $outputDirectory 'LuckySpin-Compatible-3.0.0-x86.exe'
    Copy-Item -LiteralPath target/i686-pc-windows-msvc/release/lucky-spin-compatible.exe -Destination $outputFile -Force
    Write-Output "已生成 $outputFile"
} finally {
    $env:RUSTFLAGS = $previousRustFlags
    Pop-Location
}
