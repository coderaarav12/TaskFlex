param([switch]$Guide,[switch]$Motion,[switch]$Bottom,[switch]$Docked)
# Run in a disposable profile, without reserving space or taking keys.
$ErrorActionPreference='Stop'
Push-Location $PSScriptRoot
$previousHome=$env:TASKFLEX_HOME
$previousTest=$env:TASKFLEX_TEST
$previousRoundtrip=$env:TASKFLEX_ROUNDTRIP
$lab=(New-Item -ItemType Directory -Path ("target\live-"+[guid]::NewGuid().ToString("N"))).FullName
$exe=Join-Path $lab 'TaskFlex.exe'
$env:TASKFLEX_TEST='1'
$env:TASKFLEX_HOME=$lab
if (!('TaskFlexShellState' -as [type])) {
    Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
public static class TaskFlexShellState {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    static extern IntPtr FindWindowEx(IntPtr parent,IntPtr after,string kind,string text);
    [DllImport("user32.dll")]static extern bool IsWindowVisible(IntPtr handle);
    [StructLayout(LayoutKind.Sequential)]
    struct Data {public int size;public IntPtr window;public uint callback,edge;public int left,top,right,bottom;public IntPtr param;}
    [DllImport("shell32.dll")]static extern UIntPtr SHAppBarMessage(uint command, ref Data data);
    public static string Read(){
        var s=new Data();s.size=Marshal.SizeOf(s);int n=0,visible=0;
        foreach(string kind in new[]{"Shell_TrayWnd","Shell_SecondaryTrayWnd"}){
            IntPtr w=IntPtr.Zero;
            while((w=FindWindowEx(IntPtr.Zero,w,kind,null))!=IntPtr.Zero){
                n++;if(IsWindowVisible(w))visible++;
            }
        }
        return n+" taskbars | "+visible+" visible | auto-hide "+((SHAppBarMessage(4,ref s).ToUInt64()&1)==1);
    }
}
"@
}
function Get-TaskbarState {
    [TaskFlexShellState]::Read()+" | "+[System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea.ToString()
}
function Save-PreviewFrame([string]$name) {
    $bmp=if($Guide){[System.Drawing.Bitmap]::new(520,440)}elseif($Motion){[System.Drawing.Bitmap]::new(154,150)}else{[System.Drawing.Bitmap]::new(108,26)}
    $graphics=[System.Drawing.Graphics]::FromImage($bmp)
    try{
        if($Guide){
            $s=[System.Windows.Forms.Screen]::PrimaryScreen.Bounds
            $graphics.CopyFromScreen([int](($s.Width-520)/2),[int](($s.Height-440)/2)-12,0,0,$bmp.Size)
        }elseif($Motion){
            $y=if($Bottom){[System.Windows.Forms.Screen]::PrimaryScreen.Bounds.Height-$bmp.Height}else{0}
            $graphics.CopyFromScreen(0,$y,0,0,$bmp.Size)
        }else{$graphics.CopyFromScreen(16,18,0,0,$bmp.Size)}
        $bmp.Save("$lab\$name.png",[System.Drawing.Imaging.ImageFormat]::Png)
    }finally{$graphics.Dispose();$bmp.Dispose()}
}
$app=$null
try{
    & .\build.ps1 -Destination $lab -SkipRust
    @"
[general]
welcomed=true
[look]
theme="dark"
accent="#9982F3"
glass="solid"
[bar]
order=[{flex=5},{flex=25},{flex=28},"tokens","status","pill","apps","show-desktop"]
stacks=[[5,6]]
alignment=1
edge="top"
reserve_space=false
all_screens=false
pins=[]
[home]
notifications=false
[alerts]
in_pill=false
codes=false
[feeds]
clipboard=false
"@ | Set-Content "$lab\config.toml" -Encoding ascii
    Add-Type -AssemblyName System.Windows.Forms,System.Drawing
    & .\settings\build.ps1 -Output "$lab\TaskFlex.Settings.exe" -Verify
    $env:TASKFLEX_ROUNDTRIP='1'
    if($Motion){
        $env:TASKFLEX_ROUNDTRIP='3'
        $config=Get-Content "$lab\config.toml" -Raw
        $config=$config.Replace('glass="solid"','glass="live"').Replace('order=[{flex=5},{flex=25},{flex=28},"tokens","status","pill","apps","show-desktop"]','order=["apps","status","pill","show-desktop"]').Replace('stacks=[[5,6]]','floating_panels=false')
        if($Bottom){$config=$config.Replace('edge="top"','edge="bottom"')}
        if($Docked){$config=$config.Replace('reserve_space=false','reserve_space=true')}
        $config | Set-Content "$lab\config.toml" -Encoding ascii
    }
    if($Guide) {
        $env:TASKFLEX_ROUNDTRIP='4'
        $config=(Get-Content "$lab\config.toml" -Raw).Replace("welcomed=true","welcomed=false").Replace("reserve_space=false","reserve_space=true")
        $config | Set-Content "$lab\config.toml" -Encoding ascii
    }
    $before=Get-TaskbarState
    "Before $before"
    $app=Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--try' -PassThru
    if($Guide) {
        Start-Sleep -Milliseconds 2100
        if($app.HasExited){throw 'Preview stopped'}
        Save-PreviewFrame 'first'
        Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--try' -Wait
        for($i=0;$i -lt 120 -and !(Test-Path "$lab\guide.txt");$i++){Start-Sleep -Milliseconds 80}
        if(!(Test-Path "$lab\guide.txt")){throw 'Guide test did not start'}
        $elapsed=[Diagnostics.Stopwatch]::StartNew()
        foreach($t in 1540,2350,3230,4050,4920,6930){
            while($elapsed.ElapsedMilliseconds -lt $t){Start-Sleep -Milliseconds 20}
            Save-PreviewFrame "guide-$t"
        }
        Start-Sleep -Milliseconds 1500
        $saved=Get-Content "$lab\config.toml" -Raw
        if($saved -notmatch 'welcomed\s*=\s*true' -or $saved -notmatch 'reserve_space\s*=\s*false' -or $saved -notmatch '"network"'){throw 'Guide choices not saved'}
        "Welcome finished and saved Network and Floating"
        return
    }
    if($Motion){
        Start-Sleep -Milliseconds 2500
        $next=Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--try' -PassThru
        for($i=0;$i -lt 120 -and !(Test-Path "$lab\motion.txt");$i++){Start-Sleep -Milliseconds 80}
        $message=Get-Content "$lab\motion.txt" -Raw
        if($message.StartsWith('ERROR')){throw $message}
        $message
        $elapsed=[Diagnostics.Stopwatch]::StartNew()
        $i=0
        while($elapsed.ElapsedMilliseconds -lt 5300){
            if($app.HasExited){throw 'Preview stopped'}
            Save-PreviewFrame ('frame-{0:d3}' -f $i)
            $i++
            Start-Sleep -Milliseconds 22
        }
        "$i frames"
        $during=Get-TaskbarState
        "During $during"
        if($during -ne $before){throw 'Taskbar changed'}
        return
    }
    $elapsed=[Diagnostics.Stopwatch]::StartNew()
    $i=0
    while($elapsed.ElapsedMilliseconds -lt 8900) {
        [System.Windows.Forms.Application]::DoEvents()
        if($app.HasExited){throw "Early exit $($app.ExitCode)"}
        if($elapsed.ElapsedMilliseconds -gt 3300) {
            Save-PreviewFrame ('frame-{0:d3}' -f $i)
            $i++
        }
        Start-Sleep -Milliseconds 60
    }
    "$i frames"
    Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--try' -Wait
    for($i=0;$i -lt 100 -and !(Test-Path "$lab\roundtrip.txt");$i++){Start-Sleep -Milliseconds 150}
    if(!(Test-Path "$lab\roundtrip.txt")){throw 'Settings window did not report'}
    $message=Get-Content "$lab\roundtrip.txt" -Raw
    if(!$message.StartsWith('Settings changes reached')){throw $message}
    $message
    Start-Sleep -Milliseconds 1200
    @'
import sys, tomllib
with open(sys.argv[1], "rb") as f:
    cfg = tomllib.load(f)
assert cfg["search"]["list"] and cfg["search"]["tall"]
assert cfg["home"]["focus_minutes"] == 45
assert cfg["bar"]["spacing"] == 2 and cfg["bar"]["layout"] == "split"
assert cfg["look"]["theme"] == "light" and cfg["look"]["accent"] == "windows"
assert [25, 27] in cfg["bar"]["stacks"]
assert cfg["look"]["finish"]=="brushed-metal"
assert cfg["look"]["dynamic_wallpaper"] is True
assert abs(cfg["look"]["bar_transparency"]-.28)<.001 and abs(cfg["look"]["panel_transparency"]-.13)<.001
assert not cfg["bar"]["collapse_apps"] and not cfg["general"]["alt_tab"]
'@ | python -B - "$lab\config.toml"
    if ($LASTEXITCODE) {throw "Saved configuration did not match"}
    "Configuration saved"
    Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--quit' -Wait
    if(!$app.WaitForExit(5000)){throw 'First preview did not close'}
    $env:TASKFLEX_ROUNDTRIP='2'
    $app=Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--try' -PassThru
    Start-Sleep -Milliseconds 2300
    if($app.HasExited){throw 'Restart failed'}
    Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--try' -Wait
    for($i=0;$i -lt 80 -and !(Test-Path "$lab\restart.txt");$i++){Start-Sleep -Milliseconds 150}
    $result=Get-Content "$lab\restart.txt" -Raw
    if ($result -ne 'Settings survived restart') {throw $result}
    $result
    $during=Get-TaskbarState
    "During $during"
    if($during -ne $before){throw "Taskbar changed"}
}finally{
    if($app -and !$app.HasExited) {
        Start-Process -WindowStyle Hidden -FilePath $exe -ArgumentList '--quit' -Wait
        if(!$app.WaitForExit(5000)){Write-Warning "Preview did not quit"}
    }
    $after=if($before){Get-TaskbarState}
    $env:TASKFLEX_ROUNDTRIP=$previousRoundtrip
    $env:TASKFLEX_HOME=$previousHome
    $env:TASKFLEX_TEST=$previousTest
    Pop-Location
    "After $after"
    if($before -ne $after){throw "Taskbar state changed"}
}
