# Installs an unsigned test package, starts Link from it and checks what the Store version must do:
# run from the package, read the game's file, answer on 127.0.0.1 and start with Windows. Needs an
# administrator PowerShell on Windows 11 / Server 2025. Made for CI: it refuses to run where the
# game's folder already exists, because it writes a fake game file there.
param([Parameter(Mandatory)][string]$Package)
$ErrorActionPreference = 'Stop'

$gameDir = "$env:USERPROFILE/AppData/LocalLow/Snowprint/Warhammer 40,000_ Tacticus"
if (Test-Path $gameDir) { throw "$gameDir exists: not touching a real game folder" }
$origin = @{ Origin = 'https://new.tacticusplanner.app' }
$base = 'http://127.0.0.1:47823/v1'
$content = '{"store":"package test"}'
$installed = $null

function Assert($condition, $what) {
    if (-not $condition) { throw "FAILED: $what" }
    Write-Output "ok: $what"
}

try {
    New-Item -ItemType Directory $gameDir | Out-Null
    Set-Content "$gameDir/user_progression.json" $content -NoNewline

    Add-AppxPackage -Path $Package -AllowUnsigned
    $installed = Get-AppxPackage -Name 'TacticusPlanner.Link.Test'
    Assert $installed 'the package installs'

    Start-Process "shell:AppsFolder\$($installed.PackageFamilyName)!Link"
    $status = $null
    foreach ($attempt in 1..30) {
        try { $status = Invoke-RestMethod "$base/status" -Headers $origin; break } catch { Start-Sleep 1 }
    }
    Assert $status 'Link answers on 127.0.0.1'

    $process = Get-Process tacticus-planner-link
    Assert ($process.Path -like "$($installed.InstallLocation)*") "it runs from the package ($($process.Path))"
    Assert $status.gameFolderFound 'it finds the game folder'
    $served = Invoke-WebRequest "$base/files/user-progression" -Headers $origin
    $body = if ($served.Content -is [byte[]]) { [Text.Encoding]::UTF8.GetString($served.Content) } else { $served.Content }
    Assert ($body -eq $content) 'it serves the game file unchanged'

    # 2 = enabled, see Windows.ApplicationModel.StartupTaskState.
    $task = "HKCU:\Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\$($installed.PackageFamilyName)\StartWithWindows"
    Assert ((Get-ItemProperty $task).State -eq 2) 'it starts with Windows'
}
finally {
    Get-Process tacticus-planner-link -ErrorAction SilentlyContinue | Stop-Process -Force
    if ($installed) { Remove-AppxPackage $installed.PackageFullName }
    Remove-Item -Recurse -Force $gameDir -ErrorAction SilentlyContinue
}
Assert (-not (Get-AppxPackage -Name 'TacticusPlanner.Link.Test')) 'it uninstalls'
