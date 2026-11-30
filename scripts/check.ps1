$ErrorActionPreference = 'Stop'
$projectRoot = Split-Path -Parent $PSScriptRoot

function Invoke-CargoCheck {
    param([string[]] $CargoArguments)
    & cargo @CargoArguments
    if ($LASTEXITCODE -ne 0) {
        throw "Cargo check failed: $($CargoArguments -join ' ')"
    }
}

Push-Location -LiteralPath $projectRoot
try {
    & node --test tests/friend_requests.cjs tests/macos_adapter.cjs
    if ($LASTEXITCODE -ne 0) { throw 'Framework adapter checks failed.' }
    & (Join-Path $PSScriptRoot 'check-release.ps1')
    & (Join-Path $PSScriptRoot 'check-install.ps1')
    & powershell.exe -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot 'check-install.ps1')
    if ($LASTEXITCODE -ne 0) { throw 'Windows PowerShell installer checks failed.' }
    Invoke-CargoCheck -CargoArguments @('fmt', '--all', '--', '--check')
    Invoke-CargoCheck -CargoArguments @('clippy', '--all-targets', '--offline', '--locked', '--', '-D', 'warnings')
    Invoke-CargoCheck -CargoArguments @('test', '--offline', '--locked')
    Invoke-CargoCheck -CargoArguments @('build', '--release', '--offline', '--locked', '--target', 'x86_64-pc-windows-msvc')
    & (Join-Path $PSScriptRoot 'check-package.ps1')
}
finally {
    Pop-Location
}
