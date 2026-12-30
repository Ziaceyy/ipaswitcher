# Publie une version pour Windows et Mac : les ordinateurs où IPASwitcher est installé la proposent d'eux-mêmes.
# Usage : ./scripts/publier.ps1 -Version 1.0.1 -Notes "What changed" -NotesFr "Ce qui change"
# Il faut GitHub CLI connecté (gh auth login) et la clé de signature, qui ne quitte jamais ce PC.
param(
  [Parameter(Mandatory)][ValidatePattern('^\d+\.\d+\.\d+$')][string]$Version,
  [Parameter(Mandatory)][string]$Notes,
  [Parameter(Mandatory)][string]$NotesFr,
  [string]$Key = "$HOME\.tauri\ipaswitcher.key"
)
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $true
Set-Location (Split-Path $PSScriptRoot)

$repo = 'Ziaceyy/ipaswitcher'
$Notes = "$($Notes.Trim())`n`n---`n`n$($NotesFr.Trim())".Replace("`r`n", "`n") # l'app montre la moitié de sa langue
if (-not (Test-Path $Key)) { throw "Clé de signature introuvable : $Key" }
if (gh release list --repo $repo --json tagName -q '.[].tagName' | Where-Object { $_ -eq "v$Version" }) { throw "La version $Version est déjà publiée" }

$toml = [IO.File]::ReadAllText("$PWD/src-tauri/Cargo.toml")
[IO.File]::WriteAllText("$PWD/src-tauri/Cargo.toml", ([regex]'(?m)^version = ".*"').Replace($toml, "version = `"$Version`"", 1))
npm test
if (git status --porcelain) { git add -A; git commit -m "IPASwitcher $Version" }
git push origin HEAD:main

# Le Mac de GitHub travaille pendant que ce PC construit la version Windows.
$sha = git rev-parse HEAD
function Get-MacRun { gh run list --workflow mac.yml --commit $sha --json databaseId,conclusion | ConvertFrom-Json | Where-Object { $_.conclusion -in '', 'success' } | Select-Object -First 1 }
$run = Get-MacRun
if (-not $run) {
  gh workflow run mac.yml --ref main
  for ($i = 0; -not $run -and $i -lt 30; $i++) { Start-Sleep 2; $run = Get-MacRun }
  if (-not $run) { throw "La construction Mac n'a pas démarré" }
}

# Sans cela, Rust écrit le dossier personnel (C:\Users\…) dans l'exécutable publié.
$env:RUSTFLAGS = "--remap-path-prefix=$HOME=~ --remap-path-prefix=$PWD=ipaswitcher"
$env:TAURI_SIGNING_PRIVATE_KEY = $Key
$env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD ??= ''
$out = 'src-tauri/target/publication'
if (Test-Path $out) { Remove-Item -Recurse $out }
$null = New-Item -ItemType Directory $out
try {
  npm run installer
  gh run watch $run.databaseId --exit-status --interval 20 | Out-Null
  gh run download $run.databaseId --name mac --dir $out
  Remove-Item Env:TAURI_SIGNING_PRIVATE_KEY # la commande refuse la clé donnée deux fois
  npx tauri signer sign --private-key-path $Key --app-version $Version "$out/IPASwitcher.app.tar.gz" | Out-Null
} finally { Remove-Item Env:RUSTFLAGS, Env:TAURI_SIGNING_PRIVATE_KEY, Env:TAURI_SIGNING_PRIVATE_KEY_PASSWORD -ErrorAction SilentlyContinue }

$built = "src-tauri/target/release/bundle/nsis/IPASwitcher_${Version}_x64-setup.exe"
Copy-Item $built "$out/IPASwitcher-setup.exe"
$url = "https://github.com/$repo/releases/download/v$Version"
$mac = @{ signature = (Get-Content "$out/IPASwitcher.app.tar.gz.sig" -Raw).Trim(); url = "$url/IPASwitcher.app.tar.gz" }
@{
  version = $Version; notes = $Notes; pub_date = (Get-Date).ToUniversalTime().ToString('yyyy-MM-ddTHH:mm:ssZ')
  platforms = @{
    'windows-x86_64' = @{ signature = (Get-Content "$built.sig" -Raw).Trim(); url = "$url/IPASwitcher-setup.exe" }
    'darwin-aarch64' = $mac
    'darwin-x86_64' = $mac
  }
} | ConvertTo-Json -Depth 4 | Set-Content "$out/latest.json"

git tag "v$Version"
git push origin "v$Version"
gh release create "v$Version" "$out/IPASwitcher-setup.exe" "$out/IPASwitcher.dmg" "$out/IPASwitcher.app.tar.gz" "$out/latest.json" --repo $repo --title "IPASwitcher $Version" --notes $Notes
Write-Host "Publié : https://github.com/$repo/releases/latest"
