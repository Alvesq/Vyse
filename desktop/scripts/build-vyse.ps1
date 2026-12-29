# Run from Windows x64 with Rust MSVC and a Windows SDK.
[CmdletBinding()]
param(
    [string]$ToolsRoot,
    [string]$Artifacts,
    [ValidateSet('fastdev','release')][string]$Profile = 'fastdev',
    [switch]$PackageOnly,
    [switch]$Zip
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
if (!$Artifacts) { $Artifacts = Join-Path $root 'target' }
$Artifacts = [System.IO.Path]::GetFullPath($Artifacts)
Push-Location $root
try {
    if (-not $PackageOnly) {
        if ($ToolsRoot) {
            $t = (Resolve-Path $ToolsRoot).Path
            $vc = Join-Path $t 'VC\Tools\MSVC\14.44.35207'
            $sdk = Join-Path $t 'c'
            $inc = "$sdk\Include\10.0.22621.0"
            if (-not (Test-Path "$vc\lib\x64\msvcprt.lib") -or -not (Test-Path "$sdk\um\x64\kernel32.lib")) {
                throw 'Incomplete MSVC or SDK in the specified ToolsRoot.'
            }
            $env:PATH = "$vc\bin\Hostx64\x64;$sdk\bin\10.0.22621.0\x64;$env:PATH"
            $env:INCLUDE = "$vc\include;$inc\ucrt;$inc\um;$inc\shared;$inc\winrt"
            $env:LIB = "$vc\lib\x64;$sdk\um\x64;$sdk\ucrt\x64"
            $env:WindowsSdkDir = "$sdk\"
            $env:WindowsSDKVersion = "10.0.22621.0\"
            $env:VCToolsInstallDir = "$vc\"
        }
        if (-not (Test-Path '.libmpv/mpv.lib') -or -not (Test-Path '.libmpv/libmpv-2.dll')) {
            & ./native/libmpv-windows.ps1
        }
        $env:LIB = "$root\.libmpv;$env:LIB"
        $env:CARGO_PROFILE_DEV_DEBUG = '0'
        $env:CARGO_PROFILE_TEST_DEBUG = '0'
        $flavor = @()
        if ($Profile -eq 'release') { $flavor = @('--release') }
        cargo build --locked -p vyse-login -p vyse-community --features vyse-community/server --target-dir "$Artifacts/community" @flavor
        if ($LASTEXITCODE) { throw 'Failed to build the account helpers.' }
        Push-Location native
        try {
            cargo build --locked --profile $Profile --target-dir $Artifacts
            if ($LASTEXITCODE) { throw 'Failed to build the native client.' }
        } finally { Pop-Location }
    }
    $helper = if ($Profile -eq 'release') { 'release' } else { 'debug' }
    $manifest = Get-Content -LiteralPath 'native/Cargo.toml' -Raw
    if ($manifest -notmatch '(?m)^version\s*=\s*"(\d+\.\d+\.\d+)"') { throw 'Expected a stable native version.' }
    $version = $Matches[1]
    $product = (Get-Item -LiteralPath "$Artifacts/$Profile/vyse-native.exe").VersionInfo
    if ($product.ProductName -ne 'Vyse' -or $product.FileVersion -ne "$version.0") {
        throw 'Rebuild the native application before packaging this version.'
    }
    $dest = Join-Path $root "target\Vyse-$version"
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item "$Artifacts/$Profile/vyse-native.exe" "$dest/Vyse.exe" -Force
    Copy-Item "$Artifacts/community/$helper/vyse-login.exe", 'LICENSE', 'THIRD-PARTY-NOTICES.md', 'native/assets/LICENSE-Keyline.md', 'VYSE.md' $dest -Force
    # A running portable copy may have an identical DLL mapped.
    $runtime = Join-Path $dest 'libmpv-2.dll'
    if (!(Test-Path -LiteralPath $runtime) -or
        (Get-FileHash -LiteralPath $runtime).Hash -ne (Get-FileHash -LiteralPath '.libmpv/libmpv-2.dll').Hash) {
        Copy-Item -LiteralPath '.libmpv/libmpv-2.dll' -Destination $runtime -Force
    }
    Copy-Item "native/vendor/rust-glass/LICENSE-MIT" "$dest/LICENSE-rust-glass" -Force
    Write-Output "$dest\Vyse.exe"
    if ($Zip) {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $file = "$dest-windows-x64.$([guid]::NewGuid()).zip"
        # Include only distributable files, even if someone has run the application here.
        $names = 'Vyse.exe','vyse-login.exe','libmpv-2.dll','LICENSE','THIRD-PARTY-NOTICES.md','LICENSE-Keyline.md','VYSE.md','LICENSE-rust-glass'
        $archive = [System.IO.Compression.ZipFile]::Open($file, [System.IO.Compression.ZipArchiveMode]::Create)
        try {
            foreach ($name in $names) {
                [System.IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                    $archive, (Join-Path $dest $name), "Vyse-$version/$name", [System.IO.Compression.CompressionLevel]::Fastest
                ) | Out-Null
            }
        } finally { $archive.Dispose() }

        $archive = [System.IO.Compression.ZipFile]::OpenRead($file)
        try {
            foreach ($name in $names) {
                $stream = $archive.GetEntry("Vyse-$version/$name").Open()
                try {
                    $expected = (Get-FileHash -LiteralPath (Join-Path $dest $name) -Algorithm SHA256).Hash
                    if ((Get-FileHash -InputStream $stream -Algorithm SHA256).Hash -ne $expected) {
                        throw "Archive validation failed for $name"
                    }
                } finally { $stream.Dispose() }
            }
        } finally { $archive.Dispose() }
        Move-Item -LiteralPath $file -Destination "$dest-windows-x64.zip" -Force
        $file = "$dest-windows-x64.zip"
        $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $(Split-Path -Leaf $file)" | Set-Content -LiteralPath "$file.sha256" -Encoding ascii
        Write-Output $file
    }
} finally { Pop-Location }
