param([Parameter(Mandatory)][string]$Output,[switch]$Verify)
$ErrorActionPreference="Stop"
$framework="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
Push-Location $PSScriptRoot
try {
    $extra=@('/r:System.Net.Http.dll','/resource:..\installer\update-public.xml,TaskFlex.UpdateKey')
    if($Verify){$extra+="/define:VERIFY_WINDOW"}
    & "$framework\csc.exe" @extra /nologo /codepage:65001 /optimize+ /target:winexe /platform:x64 "/out:$Output" /win32icon:..\crates\shell\res\TaskFlex.ico /resource:..\crates\shell\res\TaskFlex.ico,TaskFlex.ico "/r:$framework\WPF\PresentationCore.dll" "/r:$framework\WPF\PresentationFramework.dll" "/r:$framework\WPF\WindowsBase.dll" /r:System.Xaml.dll /r:System.Windows.Forms.dll /r:System.Web.Extensions.dll *.cs
    if($LASTEXITCODE){throw 'Settings build failed'}
} finally {Pop-Location}
