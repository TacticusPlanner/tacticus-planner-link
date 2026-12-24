# Packs the built Link exe into the MSIX package that the Microsoft Store takes (Windows only, needs
# the Windows SDK). Run `npx @tauri-apps/cli@^2 build` first.
#
# Without identity arguments it builds an unsigned test package: Windows 11 installs it from an
# administrator PowerShell with `Add-AppxPackage -AllowUnsigned`. The Store signs the real one; its
# identity is in Partner Center, Product management > Product identity.
param(
    # x.y.z; the fourth part of a package version is reserved for the Store. The Store also refuses
    # packages whose first part is 0.
    [Parameter(Mandatory)][string]$Version,
    [string]$IdentityName = 'TacticusPlanner.Link.Test',
    # Windows only installs an unsigned package whose publisher carries this fixed OID.
    [string]$Publisher = 'CN=Tacticus Planner Link Test, OID.2.25.311729368913984317654407730594956997722=1',
    [string]$PublisherDisplayName = 'Tacticus Planner',
    [string]$OutDir = 'target/release/bundle/msix'
)
$ErrorActionPreference = 'Stop'
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "Version must be x.y.z, got '$Version'" }

$root = Resolve-Path "$PSScriptRoot/../.."
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}/Windows Kits/10/bin/10.*/x64/makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
if (-not $sdk) { throw 'makeappx.exe not found: install the Windows SDK' }
$makepri = Join-Path $sdk.DirectoryName 'makepri.exe'

$out = Join-Path $root $OutDir
$layout = Join-Path $out 'layout'
Remove-Item -Recurse -Force $out -ErrorAction SilentlyContinue
New-Item -ItemType Directory $layout | Out-Null
Copy-Item "$root/target/release/tacticus-planner-link.exe" $layout
Copy-Item -Recurse "$root/src-tauri/store/Assets" $layout

$manifest = Get-Content "$root/src-tauri/store/AppxManifest.xml" -Raw
$tokens = @{
    IDENTITY_NAME          = $IdentityName
    PUBLISHER              = $Publisher
    PUBLISHER_DISPLAY_NAME = $PublisherDisplayName
    VERSION                = "$Version.0"
}
foreach ($token in $tokens.Keys) {
    $manifest = $manifest.Replace("{$token}", [Security.SecurityElement]::Escape($tokens[$token]))
}
Set-Content "$layout/AppxManifest.xml" $manifest -Encoding utf8

# The resource index lets Windows pick the icon that fits the screen's scale.
$config = Join-Path $out 'priconfig.xml'
& $makepri createconfig /cf $config /dq en-US /o
if ($LASTEXITCODE) { throw 'makepri createconfig failed' }
& $makepri new /pr $layout /cf $config /mn "$layout/AppxManifest.xml" /of "$layout/resources.pri" /o
if ($LASTEXITCODE) { throw 'makepri new failed' }

$package = Join-Path $out "Tacticus.Planner.Link_${Version}_x64.msix"
& $sdk.FullName pack /d $layout /p $package /o
if ($LASTEXITCODE) { throw 'makeappx failed' }
Remove-Item -Recurse -Force $layout, $config
Write-Output $package
