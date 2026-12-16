# Build the Windows release assets: the signed portable zip used by in-app
# updates and the Inno Setup installer wizard, both signed when a code-signing
# certificate secret is configured.
param(
    [Parameter(Mandatory = $true)][string]$Tag,
    [Parameter(Mandatory = $true)][string]$Target,
    [string]$Platform = "windows-x86_64"
)

$ErrorActionPreference = "Stop"

$root = (Resolve-Path (Join-Path $PSScriptRoot "../..")).Path
Set-Location $root

$version = $Tag.TrimStart("v")
$name = "dedupe-$Tag-$Platform"
$stage = Join-Path $root "staging/dedupe"
$dist = Join-Path $root "dist"
$binary = if ($env:DEDUPE_BINARY) { $env:DEDUPE_BINARY } else { Join-Path $root "target/$Target/release/dedupe.exe" }

if (-not (Test-Path -LiteralPath $binary)) {
    throw "built binary not found at $binary"
}

if (Test-Path -LiteralPath (Join-Path $root "staging")) {
    Remove-Item -Recurse -Force (Join-Path $root "staging")
}
New-Item -ItemType Directory -Force -Path (Join-Path $stage "nsh/assets"), $dist | Out-Null

Copy-Item -LiteralPath $binary -Destination (Join-Path $stage "dedupe.exe")
Copy-Item -LiteralPath (Join-Path $root "assets/updater.json") -Destination (Join-Path $stage "nsh/assets/nsh-updater.json")
@{ id = "com.naterminch.dedupe"; name = "dedupe"; version = $version } |
    ConvertTo-Json -Compress |
    Set-Content -Encoding ascii -NoNewline (Join-Path $stage "nsh/app.json")

$work = New-Item -ItemType Directory -Path (Join-Path ([IO.Path]::GetTempPath()) ("dedupe-package-" + [guid]::NewGuid().ToString("N")))
$script:pfx = $null
$script:signing = $false
$script:signtool = $null

function Find-SignTool {
    $cmd = Get-Command signtool.exe -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    $roots = @(
        "${env:ProgramFiles(x86)}\Windows Kits\10\bin",
        "$env:ProgramFiles\Windows Kits\10\bin"
    )
    foreach ($base in $roots) {
        if (Test-Path -LiteralPath $base) {
            $found = Get-ChildItem -LiteralPath $base -Filter signtool.exe -Recurse -ErrorAction SilentlyContinue |
                Where-Object { $_.FullName -match '\\x64\\signtool\.exe$' } |
                Sort-Object FullName -Descending |
                Select-Object -First 1
            if ($found) { return $found.FullName }
        }
    }
    return $null
}

function Sign-Artifact([string]$file) {
    if (-not $script:signing) { return }
    $tool = $script:signtool
    $signArgs = @(
        "sign", "/fd", "SHA256", "/f", $script:pfx,
        "/tr", "http://timestamp.digicert.com", "/td", "SHA256"
    )
    if ($env:WINDOWS_CERTIFICATE_PASSWORD) {
        $signArgs += @("/p", $env:WINDOWS_CERTIFICATE_PASSWORD)
    }
    $signArgs += $file
    & $tool @signArgs
    if ($LASTEXITCODE -ne 0) { throw "signing $file failed" }
    & $tool verify /pa /v $file
    if ($LASTEXITCODE -ne 0) { throw "verifying the signature on $file failed" }
}

try {
    if ($env:WINDOWS_CERTIFICATE_PFX) {
        $script:signtool = Find-SignTool
        if (-not $script:signtool) {
            throw "signtool.exe not found (install the Windows SDK signing tools)"
        }
        $script:pfx = Join-Path $work.FullName "dedupe-signing.pfx"
        $encoded = $env:WINDOWS_CERTIFICATE_PFX -replace '\s', ''
        [IO.File]::WriteAllBytes($script:pfx, [Convert]::FromBase64String($encoded))
        $script:signing = $true
        Sign-Artifact (Join-Path $stage "dedupe.exe")
    } else {
        Write-Warning "WINDOWS_CERTIFICATE_PFX is not set: the Windows executable and installer are unsigned."
    }

    # The updater archive holds one top-level directory,
    # dedupe/ (dedupe.exe + nsh/...), so nsh-updater can swap its entries into
    # the installed directory.
    $zip = Join-Path $dist "$name.zip"
    if (Test-Path -LiteralPath $zip) { Remove-Item -Force -LiteralPath $zip }
    Compress-Archive -Path $stage -DestinationPath $zip -Force

    $isccCandidates = @(
        "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
        "$env:ProgramFiles\Inno Setup 6\ISCC.exe"
    )
    $iscc = $isccCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
    if (-not $iscc) {
        $choco = Get-Command choco.exe -ErrorAction SilentlyContinue
        if (-not $choco) {
            throw "Inno Setup 6 is not installed and Chocolatey is unavailable to install it"
        }
        & choco.exe install innosetup -y --no-progress
        if ($LASTEXITCODE -ne 0) { throw "installing Inno Setup failed" }
        $iscc = $isccCandidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
        if (-not $iscc) { throw "Inno Setup 6 was installed but ISCC.exe was not found" }
    }

    & $iscc "/DAppVersion=$version" "/DVersionInfoVersion=$version.0" "/DOutputName=$name-setup" (Join-Path $root "packaging/windows/dedupe.iss")
    if ($LASTEXITCODE -ne 0) { throw "Inno Setup failed" }
    $setup = Join-Path $dist "$name-setup.exe"
    if (-not (Test-Path -LiteralPath $setup)) { throw "expected installer was not created at $setup" }

    Sign-Artifact $setup
    Write-Host "built $zip and $setup"
} finally {
    if (Test-Path -LiteralPath $work.FullName) {
        Remove-Item -Recurse -Force -LiteralPath $work.FullName -ErrorAction SilentlyContinue
    }
}
