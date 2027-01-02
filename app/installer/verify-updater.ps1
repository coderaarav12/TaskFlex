# Use -SandboxWork only with output from pack.ps1 -Sandbox. Without it, download and verify only.
param([string]$SandboxWork)
$ErrorActionPreference='Stop'
$root=Split-Path -Parent $PSScriptRoot
$public=Join-Path $PSScriptRoot 'update-public.xml'
$key=$public
$flags=@()
if($SandboxWork){
    $lab=(Resolve-Path -LiteralPath $SandboxWork).Path
    $key=Join-Path $lab 'test-public.xml'
    if(!(Test-Path -LiteralPath $key) -or (Get-Content -Raw $key).Trim() -eq (Get-Content -Raw $public).Trim()){throw 'Sandbox key required.'}
    $flags+='/define:SANDBOX_UPDATE'
}else{
    $lab=(New-Item -ItemType Directory -Path "$root\target\verify-client-$([Guid]::NewGuid().ToString('N'))").FullName
}
& "$env:windir\Microsoft.NET\Framework64\v4.0.30319\csc.exe" /nologo /target:exe /platform:x64 /r:System.Web.Extensions.dll /r:System.Net.Http.dll @flags "/resource:$key,TaskFlex.UpdateKey" "/out:$lab\TestUpdater.exe" "$root\settings\UpdateClient.cs" "$PSScriptRoot\TestUpdater.cs"
if($LASTEXITCODE){throw 'Client compile failed'}
if(!$SandboxWork){
    & "$lab\TestUpdater.exe"
    if($LASTEXITCODE){throw 'GitHub update tests failed'}
    Get-FileHash "$lab\TaskFlexSetup-1.1.1.exe"
    return
}
$previous=@{}
foreach($name in 'TASKFLEX_TEST_DIR','TASKFLEX_TEST','TASKFLEX_HOME'){$previous[$name]=[Environment]::GetEnvironmentVariable($name)}
try{
    $sandbox=(New-Item -ItemType Directory -Path "$lab\worker-$([Guid]::NewGuid().ToString('N'))").FullName
    $env:TASKFLEX_TEST_DIR=$sandbox
    $env:TASKFLEX_TEST='1'
    $env:TASKFLEX_HOME="$sandbox\Profile"
    [IO.File]::WriteAllText("$sandbox\.taskflex-sandbox",'Isolated update test')
    [IO.File]::WriteAllText("$sandbox\connections.bin",'Fixture account')
    $client=Start-Process -FilePath "$lab\TestUpdater.exe" -WorkingDirectory $lab -PassThru -Wait -WindowStyle Hidden -RedirectStandardError "$sandbox\worker.log"
    if($client.ExitCode){throw (Get-Content "$sandbox\worker.log" -Raw)}
    $deadline=(Get-Date).AddSeconds(90)
    while(!(Test-Path "$sandbox\restarted.json") -and (Get-Date) -lt $deadline){
        if(Test-Path "$lab\setup-error.log"){throw (Get-Content "$lab\setup-error.log" -Raw)}
        Start-Sleep -Milliseconds 250
    }
    if(!(Test-Path "$sandbox\restarted.json")){throw 'The shell did not restart.'}
    $state=Get-Content "$sandbox\restarted.json" -Raw | ConvertFrom-Json
    if(!$state.cfg.general.automatic_updates){throw 'Updates disabled on restart.'}
    if([IO.File]::ReadAllText("$sandbox\connections.bin") -cne 'Fixture account'){throw 'Account fixture changed.'}
    foreach($file in 'TaskFlex.exe','TaskFlex.Settings.exe','widgets\provider.pyc','NOTICE.txt'){
        if((Get-FileHash "$sandbox\$file").Hash -ne (Get-FileHash "$lab\payload\$file").Hash){throw "Incorrect $file"}
    }
    "Signed sandbox update, restart, payload, default setting and account fixture passed in $sandbox."
}finally{
    foreach($name in $previous.Keys){[Environment]::SetEnvironmentVariable($name,$previous[$name])}
}
