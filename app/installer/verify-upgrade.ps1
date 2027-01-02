param([Parameter(Mandatory)][string]$Work, [Parameter(Mandatory)][string]$Previous)
$ErrorActionPreference='Stop'
$work=(Resolve-Path -LiteralPath $Work).Path
$previous=(Resolve-Path -LiteralPath $Previous).Path
$version=[version]'1.1.1'
$file="TaskFlexSetup-$version.exe"
$setup=Join-Path $work $file
$sandbox=Join-Path $work 'Sandbox'
if(!(Test-Path -LiteralPath "$work\test-public.xml")){throw 'Only a sandbox installer may be used.'}
$env:TASKFLEX_TEST_DIR=$sandbox
$env:TASKFLEX_TEST='1'
$env:TASKFLEX_HOME=Join-Path $work 'MockProfile'
$lab=New-Item -ItemType Directory -Path $sandbox
[IO.File]::WriteAllText("$sandbox\.taskflex-sandbox",'Isolated update test')
$prefs="small,keepWindows,noUpdates"+[char]10+"+Apps"
[IO.File]::WriteAllText("$sandbox\taskflex.settings",$prefs)
[IO.File]::WriteAllText("$sandbox\connections.bin",'synthetic data')
& "$previous\build.ps1" -Output "$sandbox\TaskFlex.exe" -Version '1.0.1' -TestPublicKey "$work\test-public.xml"
Copy-Item -LiteralPath "$previous\catalog.txt","$previous\brands.txt" -Destination $sandbox
$framework="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
& "$framework\csc.exe" /nologo /platform:x64 /target:exe "/out:$sandbox\TestClient.exe" "$PSScriptRoot\TestClient.cs"
if($LASTEXITCODE){throw 'Could not build legacy test harness.'}
$clientProcess=Start-Process -FilePath "$sandbox\TestClient.exe" -WorkingDirectory $sandbox -PassThru -Wait -WindowStyle Hidden -RedirectStandardError "$work\client.log"
if($clientProcess.ExitCode){throw (Get-Content "$work\client.log" -Raw)}
$deadline=(Get-Date).AddSeconds(90)
while(!(Test-Path "$sandbox\restarted.json") -and (Get-Date) -lt $deadline){
    if(Test-Path "$work\setup-error.log"){throw (Get-Content "$work\setup-error.log" -Raw)}
    Start-Sleep -Milliseconds 300
}
if(!(Test-Path "$sandbox\restarted.json")){throw 'Installer did not restart the new shell.'}
Start-Sleep -Milliseconds 500
$state=Get-Content "$sandbox\restarted.json" -Raw|ConvertFrom-Json
if(!$state.cfg -or $null -eq $state.cfg.look.dynamic_wallpaper){throw 'Unexpected restart state.'}
if([IO.File]::ReadAllText("$sandbox\taskflex.settings") -cne $prefs -or [IO.File]::ReadAllText("$sandbox\connections.bin") -cne 'synthetic data'){throw 'Legacy files changed.'}
foreach($name in 'TaskFlex.exe','TaskFlex.Settings.exe','LICENSE','NOTICE.txt','widgets\provider.pyc','widgets\runtime\python.exe'){
    if((Get-FileHash "$sandbox\$name").Hash -ne (Get-FileHash "$work\payload\$name").Hash){throw "Mismatched $name"}
}
if(Get-ChildItem "$sandbox\widgets\*.py"){throw 'Uncompiled first-party adapter.'}
if([IO.File]::ReadAllText("$sandbox\previous-version.txt") -ne '1.0.1'){throw 'Upgrade marker missing.'}
'The 1.0.1 client verified the test signature and rejected altered signatures and versions. The 1.1.1 shell restarted with the legacy fixture files preserved.'
