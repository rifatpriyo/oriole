# Writes latest.json, the file installed copies read to find a new version.
# Run it after `pnpm tauri build`, then upload latest.json to the GitHub release
# v<version> together with the installer and its .sig file.
#
#   powershell -ExecutionPolicy Bypass -File scripts/release-manifest.ps1
#
# The notes people see in the update popup come from this version's section in
# CHANGELOG.md. To use others, pass -Notes "What changed" or -NotesFile notes.md.
#
# It only reads the changelog and the build output. Nothing is uploaded.

param(
  [string]$Notes = '',
  [string]$NotesFile = ''
)

$ErrorActionPreference = 'Stop'

$root = Split-Path -Parent $PSScriptRoot
$config = Get-Content -Raw -Encoding UTF8 (Join-Path $root 'src-tauri/tauri.conf.json') | ConvertFrom-Json
$version = $config.version
$bundle = Join-Path $root 'src-tauri/target/release/bundle/nsis'
$name = "$($config.productName)_${version}_x64-setup.exe"
$installer = Join-Path $bundle $name
$signature = "$installer.sig"

if (-not (Test-Path -LiteralPath $installer)) {
  throw "$name was not found in $bundle. Run pnpm tauri build first."
}
if (-not (Test-Path -LiteralPath $signature)) {
  throw "$name.sig was not found. Set TAURI_SIGNING_PRIVATE_KEY and build again."
}
if ((Get-Item -LiteralPath $signature).LastWriteTimeUtc -lt (Get-Item -LiteralPath $installer).LastWriteTimeUtc) {
  throw "$name.sig is older than the installer, so it belongs to an earlier build. Build again with the signing key set."
}

if ($NotesFile) {
  if ($Notes) { throw 'Pass -Notes or -NotesFile, not both.' }
  if (-not (Test-Path -LiteralPath $NotesFile)) { throw "$NotesFile was not found." }
  $Notes = [string](Get-Content -Raw -Encoding UTF8 -LiteralPath $NotesFile)
} elseif (-not $Notes) {
  # From this version's heading, such as "## v0.6.0" or "## [0.6.0] - 2026-12-20",
  # up to the next one.
  $wanted = '^##\s+\[?v?' + [regex]::Escape($version) + '\]?(\s|$)'
  $section = New-Object System.Collections.Generic.List[string]
  $inside = $false
  foreach ($line in Get-Content -Encoding UTF8 -LiteralPath (Join-Path $root 'CHANGELOG.md')) {
    if ($line -match '^##\s') {
      if ($inside) { break }
      $inside = $line -match $wanted
    } elseif ($inside) {
      $section.Add($line)
    }
  }
  # The line between two versions is not part of the notes.
  $Notes = ($section -join "`n") -replace '\s*\n-{3,}\s*$', ''
  if (-not $Notes.Trim()) {
    throw "CHANGELOG.md has no section for $version. Add ""## v$version"" with what changed, or pass -Notes."
  }
}
$Notes = $Notes.Trim()
$longest = 8000
if ($Notes.Length -gt $longest) {
  Write-Warning "The notes are $($Notes.Length) characters long. Only the first $longest are used."
  $Notes = $Notes.Substring(0, $longest).TrimEnd()
}

$manifest = [ordered]@{
  version   = $version
  notes     = $Notes
  pub_date  = [DateTime]::UtcNow.ToString('yyyy-MM-ddTHH:mm:ssZ', [Globalization.CultureInfo]::InvariantCulture)
  # The updater ignores this. The popup shows it before the download starts.
  size      = (Get-Item -LiteralPath $installer).Length
  platforms = [ordered]@{
    'windows-x86_64' = [ordered]@{
      signature = [IO.File]::ReadAllText($signature).Trim()
      url       = "https://github.com/rifatpriyo/oriole/releases/download/v$version/$name"
    }
  }
}

# Windows PowerShell adds a byte order mark to UTF-8 files, which the updater
# can't read, so write the file without one.
$out = Join-Path $bundle 'latest.json'
[IO.File]::WriteAllText($out, ($manifest | ConvertTo-Json -Depth 4), (New-Object Text.UTF8Encoding $false))
Write-Host "Wrote $out"
Write-Host "Upload $name, $name.sig and latest.json to the release v$version."
