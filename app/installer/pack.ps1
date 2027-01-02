param(
    [Parameter(Mandatory)][string]$Compiler,
    [Parameter(Mandatory)][string]$RuntimePath,
    [switch]$SkipRust,
    [switch]$Sandbox,
    [switch]$Sign
)
# This only builds local files. Signing never publishes any release assets.
$ErrorActionPreference='Stop'
$compilerPath=(Resolve-Path -LiteralPath $Compiler).Path
$runtime=(Resolve-Path -LiteralPath $RuntimePath).Path
$root=Split-Path -Parent $PSScriptRoot
$work=(New-Item -ItemType Directory -Path "$root\target\installer-$([Guid]::NewGuid().ToString('N'))").FullName
if($Sandbox -and $Sign){throw 'Use a temporary test key for sandbox builds.'}
Push-Location $root
try {
    & .\build.ps1 -Destination "$work\input" -RuntimePath $runtime -SkipRust:$SkipRust
    $version=(Get-Item "$work\input\TaskFlex.exe").VersionInfo.ProductVersion
    $settingsVersion=[version](Get-Item "$work\input\TaskFlex.Settings.exe").VersionInfo.ProductVersion
    if($version -notmatch '^\d+\.\d+\.\d+$' -or $version -ne $settingsVersion.ToString(3)){
        throw 'Check the shell and Settings versions.'
    }
    & "$work\input\widgets\runtime\python.exe" -B installer\stage.py $work
    if($LASTEXITCODE){throw 'Installer staging failed.'}
    $inno=@()
    $flags=@()
    if($Sandbox){$inno+='/DTestBuild=1';$flags+='/define:UPDATE_TEST'}
    & $compilerPath /Q @inno "/DBuildVersion=$version" "/DStage=$work" installer\TaskFlex.iss
    if($LASTEXITCODE){throw 'Could not build the installer engine.'}
    $stamp="$work\Version.cs"
    [IO.File]::WriteAllText($stamp,('[assembly:System.Reflection.AssemblyVersion("'+$version+'.0")][assembly:System.Reflection.AssemblyFileVersion("'+$version+'.0")]'))
    $framework="$env:windir\Microsoft.NET\Framework64\v4.0.30319"
    $setup="$work\TaskFlexSetup-$version.exe"
    $icon='crates\shell\res\TaskFlex.ico'
    $resources=@("/resource:$work\Engine.exe,Setup.Engine",'/resource:installer\SetupWindow.xaml,Setup.Layout',"/resource:$icon,Setup.Icon","/resource:$work\payload\LICENSE,Setup.License","/resource:$work\notices.txt,Setup.Notices")
    foreach($image in 'Bar','Start','Tokens','Focus'){
        $resources+="/resource:installer\screens\$image.png,Setup.$image"
    }
    & "$framework\csc.exe" /nologo /codepage:65001 /target:winexe /platform:x64 /optimize+ @flags "/out:$setup" "/win32icon:$icon" "/r:$framework\WPF\PresentationCore.dll" "/r:$framework\WPF\WindowsBase.dll" "/r:$framework\WPF\PresentationFramework.dll" /r:System.Xaml.dll @resources installer\Setup.cs $stamp
    if($LASTEXITCODE){throw 'Could not build TaskFlex Setup.'}
    if((Get-Item $setup).Length -gt 128MB){throw 'Setup exceeds the allowed update size.'}
    if($Sandbox -or $Sign){
        Add-Type -AssemblyName System.Security
        $rsa=[Security.Cryptography.RSACryptoServiceProvider]::new(3072)
        $rsa.PersistKeyInCsp=$false
        $sha=[Security.Cryptography.SHA256]::Create()
        try {
            if($Sandbox){
                [IO.File]::WriteAllText("$work\test-public.xml",$rsa.ToXmlString($false))
            }else{
                $keyFile="$env:LOCALAPPDATA\TaskFlex\Publisher\release-key.dpapi"
                $rsa.ImportCspBlob([Security.Cryptography.ProtectedData]::Unprotect([IO.File]::ReadAllBytes($keyFile),$null,'CurrentUser'))
                if($rsa.ToXmlString($false) -cne [IO.File]::ReadAllText("$PSScriptRoot\update-public.xml")){throw 'Release key mismatch.'}
            }
            $hash=$sha.ComputeHash([IO.File]::ReadAllBytes($setup))
            $message=[byte[]]([Text.Encoding]::ASCII.GetBytes("TaskFlex-v$version"+[char]10)+$hash)
            $signature=$rsa.SignData($message,'SHA256')
            if(!$rsa.VerifyData($message,'SHA256',$signature)){throw 'Invalid signature.'}
            [IO.File]::WriteAllBytes("$setup.sig",$signature)
        }finally{$sha.Dispose();$rsa.Dispose()}
    }
    "Installer directory $work"
}finally{Pop-Location}
