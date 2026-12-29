# Builds the line library for the phone app into android/. `-Apk` builds the app too, `-All` also for the emulator.
# The app is signed with the key that $env:CLAUDE_HUD_KEY names, else with the one in Keys\claude-hud-phone of the user's folder, else with the
# debug key of this PC. An installed app can only be updated by one with the same key.
param([switch]$Apk, [switch]$All)
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { "$env:LOCALAPPDATA\Android\Sdk" }
$bin = "$sdk\ndk\28.2.13676358\toolchains\llvm\prebuilt\windows-x86_64\bin"
if (-not (Test-Path $bin)) { throw "The Android NDK 28.2.13676358 is missing in $sdk" }
# No folder names of this PC in it.
$env:CARGO_ENCODED_RUSTFLAGS = "--remap-path-prefix=$env:USERPROFILE=home"
$targets = @{ 'aarch64-linux-android' = 'arm64-v8a' }
if ($All) { $targets['x86_64-linux-android'] = 'x86_64' }
$ErrorActionPreference = 'Continue'
foreach ($t in $targets.Keys) {
    Set-Item "env:CARGO_TARGET_$($t.ToUpper().Replace('-', '_'))_LINKER" "$bin\${t}26-clang.cmd"
    $u = $t.Replace('-', '_')
    Set-Item "env:CC_$u" "$bin\clang.exe"
    Set-Item "env:AR_$u" "$bin\llvm-ar.exe"
    cargo build --manifest-path "$root\Cargo.toml" -p claude-phone --release --target $t
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
    $to = "$root\android\android\app\src\main\jniLibs\$($targets[$t])"
    New-Item -ItemType Directory -Force $to | Out-Null
    Copy-Item "$root\target\$t\release\libclaude_phone.so" $to
}
if ($Apk) {
    $flutter = if (Get-Command flutter -ErrorAction SilentlyContinue) { 'flutter' } else { "$env:USERPROFILE\Tools\flutter\bin\flutter.bat" }
    $own = "$env:USERPROFILE\Keys\claude-hud-phone\key.properties"
    if (-not $env:CLAUDE_HUD_KEY -and (Test-Path $own)) { $env:CLAUDE_HUD_KEY = $own }
    $version = [regex]::Match((Get-Content "$root\android\pubspec.yaml" -Raw), '(?m)^version: (.+?)\+').Groups[1].Value
    # Dart writes the folder it is built in into the app: so it is built from a drive letter of its own.
    $drive = [char[]](90..68) | Where-Object { -not (Test-Path "${_}:\") } | Select-Object -First 1
    subst "${drive}:" $root
    if ($LASTEXITCODE) { throw 'There is no free drive letter.' }
    try {
        Push-Location "${drive}:\android"
        & $flutter build apk --release "--dart-define=VERSION=$version" --target-platform $(if ($All) { 'android-arm64,android-x64' } else { 'android-arm64' })
        $code = $LASTEXITCODE
        Pop-Location
    } finally { subst "${drive}:" /D }
    if ($code) { exit $code }
    $file = "$root\android\build\app\outputs\flutter-apk\app-release.apk"
    $zip = [IO.Compression.ZipFile]::OpenRead($file)
    try {
        foreach ($e in $zip.Entries) {
            $to = [IO.MemoryStream]::new()
            $from = $e.Open(); $from.CopyTo($to); $from.Dispose()
            $text = [Text.Encoding]::Latin1.GetString($to.ToArray())
            if ($text -match "(?i)users[\\/]+$([regex]::Escape($env:USERNAME))") { throw "$($e.FullName) names a folder of this PC." }
        }
    } finally { $zip.Dispose() }
    "$file, version $version, $([math]::Round((Get-Item $file).Length / 1MB, 1)) MB"
}
