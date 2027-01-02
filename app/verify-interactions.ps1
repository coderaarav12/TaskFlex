# Run from app with the same Rust toolchain as build.ps1. No captures or shell takeover.
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
$previous=@{}
foreach($key in 'TASKFLEX_TEST','TASKFLEX_HOME','TASKFLEX_ROUNDTRIP'){
    $previous[$key]=[Environment]::GetEnvironmentVariable($key)
}
$app=$null
try{
    cargo build --locked --profile fast -p taskflex-shell --features verify-ui
    if($LASTEXITCODE){throw 'Shell build failed'}
    $lab=(New-Item -ItemType Directory -Path ("target\check-"+[Guid]::NewGuid().ToString('N'))).FullName
    $env:TASKFLEX_HOME=$lab
    $env:TASKFLEX_TEST='1'
    $env:TASKFLEX_ROUNDTRIP='5'
    & .\build.ps1 -Destination $lab -SkipRust
    & .\settings\build.ps1 -Output "$lab\TaskFlex.Settings.exe" -Verify
    @'
[general]
welcomed=true
language="en"
[look]
theme="dark"
glass="solid"
[bar]
layout="dock"
order=["cpu","memory","tokens","pill","apps","status"]
reserve_space=true
all_screens=false
pins=[]
usage_alerts=false
collapse_apps=true
edge="top"
[home]
notifications=false
[alerts]
in_pill=false
codes=false
shots=false
[feeds]
clipboard=false
'@ | Set-Content -LiteralPath "$lab\config.toml" -Encoding ascii
    $exe="$lab\TaskFlex.exe"
    $app=Start-Process -FilePath $exe -ArgumentList '--try' -WindowStyle Hidden -WorkingDirectory $lab -PassThru
    Start-Sleep -Milliseconds 2000
    if($app.HasExited){throw 'Shell exited early'}
    $request=Start-Process -FilePath $exe -ArgumentList '--try' -WindowStyle Hidden -WorkingDirectory $lab -PassThru
    if(!$request.WaitForExit(9000)){throw 'Settings request timed out'}
    for($i=0;$i -lt 450 -and !(Test-Path "$lab\result.txt") -and !$app.HasExited;$i++){
        if(Test-Path "$lab\settings-error.log"){break}
        Start-Sleep -Milliseconds 100
    }
    if(Test-Path "$lab\interactions.txt"){Get-Content -LiteralPath "$lab\interactions.txt"}
    if(Test-Path "$lab\settings-error.log"){throw (Get-Content -LiteralPath "$lab\settings-error.log" -Raw)}
    if(!(Test-Path "$lab\result.txt")){throw 'No test result'}
    $result=Get-Content -LiteralPath "$lab\result.txt" -Raw
    if($result -ne 'PASS'){throw $result}
    Write-Output $result
}finally{
    if($app -and !$app.HasExited -and $env:TASKFLEX_HOME -eq $lab){
        Start-Process -FilePath $exe -ArgumentList '--quit' -WindowStyle Hidden -WorkingDirectory $lab -Wait
        if(!$app.WaitForExit(6000)){throw 'Isolated shell did not exit'}
    }
    foreach($key in $previous.Keys){[Environment]::SetEnvironmentVariable($key,$previous[$key])}
    Pop-Location
}
