# install.ps1: Wuji installer for Windows
#
# Downloads a built ccwuji.exe from GitHub Releases, checks it, and puts it on
# your PATH. No Rust toolchain needed.
#
# Do not pipe this script into the interpreter (`irm ... | iex`): that runs
# remote code before you can read it. Download it, review it, then run it. The
# TLS 1.2 line is for Windows PowerShell 5.1, which otherwise negotiates a
# protocol GitHub refuses. -ExecutionPolicy Bypass applies to that one run only:
#   [Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12
#   irm https://raw.githubusercontent.com/codedaptive/wuji/main/install.ps1 -OutFile install.ps1
#   # review install.ps1, then:
#   powershell -ExecutionPolicy Bypass -File .\install.ps1
#
# Uninstall (removes the program and its PATH entry):
#   powershell -ExecutionPolicy Bypass -File .\install.ps1 -Uninstall
#
# Options: [-Version v0.9.2] [-Uninstall]
#
# Environment variables:
#   CCWUJI_VERSION      release tag to install (default: latest)
#   CCWUJI_INSTALL_DIR  where the program goes (default: %LOCALAPPDATA%\ccwuji\bin)
#
# The release is checked before anything is unpacked: the zip's sha256 must
# match checksums.txt, and checksums.txt must carry a valid minisign signature
# from the key embedded below.

[CmdletBinding()]
param(
    [switch]$Uninstall,
    [string]$Version = $env:CCWUJI_VERSION
)

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

[Net.ServicePointManager]::SecurityProtocol = `
    [Net.ServicePointManager]::SecurityProtocol -bor [Net.SecurityProtocolType]::Tls12

$REPO = if ($env:CCWUJI_REPO) { $env:CCWUJI_REPO } else { "codedaptive/wuji" }
$ROOT = Join-Path $env:LOCALAPPDATA "ccwuji"
$DEFAULT_INSTALL_DIR = Join-Path $ROOT "bin"
$INSTALL_DIR = if ($env:CCWUJI_INSTALL_DIR) { $env:CCWUJI_INSTALL_DIR } else { $DEFAULT_INSTALL_DIR }
$BINARY = Join-Path $INSTALL_DIR "ccwuji.exe"

function Add-ToUserPath($dir) {
    $current = [string][Environment]::GetEnvironmentVariable("PATH", "User")
    $parts = $current -split ";" | Where-Object { $_ -ne "" }
    if ($parts -notcontains $dir) {
        [Environment]::SetEnvironmentVariable("PATH", (($parts + $dir) -join ";"), "User")
        Write-Host "  Added $dir to your user PATH (new terminals pick it up)"
    } else {
        Write-Host "  $dir is already on your user PATH"
    }
    # The running session does not see the persisted change; mirror it.
    if (($env:PATH -split ";") -notcontains $dir) { $env:PATH = "$env:PATH;$dir" }
}

function Remove-FromUserPath($dir) {
    $current = [string][Environment]::GetEnvironmentVariable("PATH", "User")
    $parts = $current -split ";" | Where-Object { $_ -ne "" -and $_ -ne $dir }
    [Environment]::SetEnvironmentVariable("PATH", ($parts -join ";"), "User")
}

# ── Uninstall ───────────────────────────────────────────────────────────────

if ($Uninstall) {
    Write-Host "Uninstalling ccwuji..."
    if (Test-Path $BINARY) {
        Remove-Item -Force $BINARY
        Write-Host "  Removed $BINARY"
    }
    # Only the default folder is ours to remove whole. With a custom
    # CCWUJI_INSTALL_DIR, remove the folder only if the program left it empty.
    if ($INSTALL_DIR -eq $DEFAULT_INSTALL_DIR) {
        if (Test-Path $ROOT) {
            Remove-Item -Recurse -Force $ROOT
            Write-Host "  Removed $ROOT"
        }
    } elseif ((Test-Path $INSTALL_DIR) -and -not (Get-ChildItem -Force $INSTALL_DIR)) {
        Remove-Item -Force $INSTALL_DIR
        Write-Host "  Removed $INSTALL_DIR"
    }
    Remove-FromUserPath $INSTALL_DIR
    Write-Host "ccwuji removed."
    exit 0
}

# ── Checks ──────────────────────────────────────────────────────────────────

# Key id BC4D1E6ABCB5B788; the same text is in distribution/minisign.pub.
# Embedded, not fetched, so whoever controls the download host cannot swap it.
$MINISIGN_PUBKEY_B64 = "RWSIt7W8ah5NvMXMLQ3+T2flXrQ+J6xoDxDrL62I+8iEkR04YIAlXa12"

function Fail($message) {
    Remove-Item -Recurse -Force $tmpDir -ErrorAction SilentlyContinue
    Write-Error $message
    exit 1
}

function Verify-MinisignSignature {
    param([string]$ChecksumsFile, [string]$SigFile, [string]$PubKeyB64)

    # PowerShell has no dependable Ed25519, so the minisign program does the
    # check. If it is missing, fetch a hash-pinned copy; the trust anchor is
    # still the embedded key, so a bad copy cannot make a bad release pass.
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Write-Host "  minisign not found; fetching the verifier..."
        try {
            $msUrl = "https://github.com/jedisct1/minisign/releases/download/0.12/minisign-0.12-win64.zip"
            $msSha256 = "37B600344E20C19314B2E82813DB2BFDCC408B77B876F7727889DBD46D539479"
            $msZip = Join-Path $tmpDir "minisign-win64.zip"
            $msDir = Join-Path $tmpDir "minisign-bin"
            Invoke-WebRequest -Uri $msUrl -OutFile $msZip -UseBasicParsing
            $got = (Get-FileHash -Path $msZip -Algorithm SHA256).Hash
            if ($got -ne $msSha256) { throw "minisign archive sha256 mismatch (expected $msSha256, got $got)" }
            Expand-Archive -Path $msZip -DestinationPath $msDir -Force
            $a = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64' -or $env:PROCESSOR_ARCHITEW6432 -eq 'ARM64') { 'aarch64' } else { 'x86_64' }
            $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe |
                     Where-Object { $_.FullName -like "*$a*" } | Select-Object -First 1
            if (-not $msExe) { $msExe = Get-ChildItem -Path $msDir -Recurse -Filter minisign.exe | Select-Object -First 1 }
            if ($msExe) { $env:Path = "$($msExe.DirectoryName);$env:Path" }
        } catch {
            Write-Host "  could not fetch minisign: $($_.Exception.Message)"
        }
    }
    if (-not (Get-Command minisign -ErrorAction SilentlyContinue)) {
        Fail "ccwuji: the release signature needs the minisign program. Install it (winget install minisign, scoop install minisign, or choco install minisign) and run this again."
    }

    $tmpPubKey = Join-Path $env:TEMP "ccwuji-pubkey-$([System.IO.Path]::GetRandomFileName()).pub"
    try {
        $content = "untrusted comment: minisign public key BC4D1E6ABCB5B788`n$PubKeyB64`n"
        [System.IO.File]::WriteAllText($tmpPubKey, $content, [System.Text.Encoding]::ASCII)
        $result = & minisign -V -p $tmpPubKey -m $ChecksumsFile -x $SigFile 2>&1
        if ($LASTEXITCODE -ne 0) {
            Fail "ccwuji: the signature on checksums.txt is not valid; the release may have been tampered with.`n$result"
        }
    } finally {
        Remove-Item -Force $tmpPubKey -ErrorAction SilentlyContinue
    }
    Write-Host "  Signature OK"
}

function Verify-Checksum {
    param([string]$File, [string]$ChecksumsFile, [string]$AssetName)
    $expected = $null
    foreach ($line in (Get-Content $ChecksumsFile -Encoding UTF8)) {
        $parts = $line -split '\s+'
        if ($parts.Count -ge 2 -and $parts[-1] -eq $AssetName) { $expected = $parts[0]; break }
    }
    if (-not $expected) { Fail "ccwuji: no checksum for '$AssetName' in checksums.txt." }
    $hash = (Get-FileHash $File -Algorithm SHA256).Hash.ToLower()
    if ($hash -ne $expected.ToLower()) {
        Fail "ccwuji: checksum mismatch for $AssetName.`n  expected: $expected`n  actual:   $hash"
    }
    Write-Host "  Checksum OK ($AssetName)"
}

# ── Install ─────────────────────────────────────────────────────────────────

if (-not $Version) {
    Write-Host "Resolving latest version..."
    try {
        $Version = (Invoke-RestMethod "https://api.github.com/repos/$REPO/releases/latest").tag_name
    } catch {
        Write-Error "Could not find the latest version. Set `$env:CCWUJI_VERSION or pass -Version."
        exit 1
    }
}
if (-not $Version.StartsWith("v")) { $Version = "v$Version" }

# PROCESSOR_ARCHITEW6432 names the real machine inside an emulated x86 shell.
$machineArch = if ($env:PROCESSOR_ARCHITEW6432) { $env:PROCESSOR_ARCHITEW6432 } else { $env:PROCESSOR_ARCHITECTURE }
$arch  = if ($machineArch -eq "ARM64") { "arm64" } else { "x64" }
$asset = "ccwuji-${Version}-windows-${arch}.zip"
$base  = "https://github.com/$REPO/releases/download/$Version"
$tmpDir = Join-Path $env:TEMP "ccwuji-install-$([System.IO.Path]::GetRandomFileName())"
New-Item -ItemType Directory -Force $tmpDir | Out-Null

Write-Host "Installing ccwuji $Version (windows-$arch)..."
foreach ($f in @($asset, "checksums.txt", "checksums.txt.minisig")) {
    try {
        Invoke-WebRequest "$base/$f" -OutFile (Join-Path $tmpDir $f)
    } catch {
        Fail "ccwuji: download failed: $base/$f`n$_"
    }
}

Write-Host "Verifying release signature..."
Verify-MinisignSignature `
    -ChecksumsFile (Join-Path $tmpDir "checksums.txt") `
    -SigFile       (Join-Path $tmpDir "checksums.txt.minisig") `
    -PubKeyB64     $MINISIGN_PUBKEY_B64

Write-Host "Verifying archive checksum..."
Verify-Checksum `
    -File          (Join-Path $tmpDir $asset) `
    -ChecksumsFile (Join-Path $tmpDir "checksums.txt") `
    -AssetName     $asset

$unpacked = Join-Path $tmpDir "unpacked"
Expand-Archive (Join-Path $tmpDir $asset) -DestinationPath $unpacked -Force
$exe = Join-Path $unpacked "ccwuji.exe"
if (-not (Test-Path $exe)) { Fail "ccwuji: the archive did not hold ccwuji.exe." }

# A signature that is present but invalid is fatal. No signature is allowed
# (integrity is already proved by minisign and the checksum).
$sig = $null
try { $sig = Get-AuthenticodeSignature $exe -ErrorAction Stop } catch { $sig = $null }
if ($null -ne $sig) {
    switch ($sig.Status) {
        "Valid"     { Write-Host "  Authenticode OK ($($sig.SignerCertificate.Subject))" }
        "NotSigned" { Write-Host "  ccwuji.exe is not Authenticode-signed; integrity was proved by minisign and the checksum." }
        default     { Fail "ccwuji: the Authenticode signature is not valid (status: $($sig.Status)); do not proceed." }
    }
}

New-Item -ItemType Directory -Force $INSTALL_DIR | Out-Null
# Windows locks a running .exe. Wait up to 60 s for running copies to finish; only then stop what is left. A ccwuji
# stopped mid-op leaves its op's intent open in the op log, and the next ccwuji command settles it (recover).
$deadline = (Get-Date).AddSeconds(60)
while ((Get-Process -Name "ccwuji" -ErrorAction SilentlyContinue) -and ((Get-Date) -lt $deadline)) {
    Start-Sleep -Milliseconds 500
}
$running = Get-Process -Name "ccwuji" -ErrorAction SilentlyContinue
if ($running) {
    Write-Host "  ccwuji is still running after 60 s; stopping it. Its open op, if any, is settled by the next ccwuji command."
    $running | Stop-Process -Force -ErrorAction SilentlyContinue
    Start-Sleep -Milliseconds 300
}
Copy-Item -Force $exe $BINARY
Write-Host "  Installed $BINARY"
Remove-Item -Recurse -Force $tmpDir

Add-ToUserPath $INSTALL_DIR

Write-Host ""
& $BINARY --version
Write-Host ""
Write-Host "Next: add the Wuji skill to your agent harnesses (optional):"
Write-Host "  ccwuji install --no-place"
if (-not (Get-Command ccwuji -ErrorAction SilentlyContinue)) {
    Write-Host ""
    Write-Host "'ccwuji' is not found by name in this terminal yet. Open a new terminal, or run $BINARY"
}
