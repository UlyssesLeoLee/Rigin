#!/usr/bin/env pwsh
# scripts/cargo-safe.ps1 — 安全调用 cargo（避免 shell 挂起）
# 用法: pwsh scripts/cargo-safe.ps1 <cargo args...>
# 例:   pwsh scripts/cargo-safe.ps1 --version
#       pwsh scripts/cargo-safe.ps1 new --lib uai-core
#       pwsh scripts/cargo-safe.ps1 build --release

$ErrorActionPreference = 'Stop'

# 设置工具链环境
$Toolchain = '1.89.0-x86_64-pc-windows-msvc'
$env:RUSTUP_TOOLCHAIN = $Toolchain
$env:CARGO_HOME = "$env:USERPROFILE\.cargo"
$env:RUSTUP_HOME = "$env:USERPROFILE\.rustup"
$env:Path = "$env:USERPROFILE\.rustup\toolchains\$Toolchain\bin;$env:Path"

# 设置离线友好选项
$env:CARGO_TERM_COLOR = 'always'
$env:CARGO_TERM_PROGRESS_WHEN = 'never'  # 避免 progress bar 干扰

# 找到 cargo 路径
$Cargo = "$env:USERPROFILE\.rustup\toolchains\$Toolchain\bin\cargo.exe"
if (-not (Test-Path $Cargo)) {
    Write-Error "cargo not found at $Cargo"
    exit 1
}

# 用 Start-Process 避免 shell 挂起
$argList = $args
$tmpOut = [System.IO.Path]::GetTempFileName()
$tmpErr = [System.IO.Path]::GetTempFileName()
try {
    $proc = Start-Process -FilePath $Cargo -ArgumentList $argList -NoNewWindow -Wait -PassThru -RedirectStandardOutput $tmpOut -RedirectStandardError $tmpErr
    $out = Get-Content $tmpOut -Raw -ErrorAction SilentlyContinue
    $err = Get-Content $tmpErr -Raw -ErrorAction SilentlyContinue
    if ($out) { Write-Host $out -NoNewline }
    if ($err) { Write-Host $err -NoNewline }
    exit $proc.ExitCode
} finally {
    Remove-Item $tmpOut, $tmpErr -ErrorAction SilentlyContinue
}
