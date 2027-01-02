# Exercise the argument builder in isolation. No wallpaper player is launched.
$ErrorActionPreference = 'Stop'
$src = Get-Content -LiteralPath "$PSScriptRoot\settings\LiveCommands.cs" -Raw
Add-Type -TypeDefinition $src.Replace('static class LiveCommands','public static class LiveCommands')
function Assert-WallpaperResult($Actual,$Expected) {
    if ($Actual -cne $Expected) { throw "Expected [$Expected] but received [$Actual]" }
}
function Assert-WallpaperRejection([string]$Action,[string]$File,[int]$Monitor) {
    try { [void][LiveCommands]::Arguments($Action,$File,$Monitor) }
    catch [System.ArgumentException] { return }
    throw "Unexpectedly accepted $Action $File $Monitor"
}
$video = 'D:\Videos\Aurora & stars 01.MP4'
Assert-WallpaperResult ([LiveCommands]::Arguments('apply',$video,0)) 'setwp --file "D:\Videos\Aurora & stars 01.MP4"'
Assert-WallpaperResult ([LiveCommands]::Arguments('apply',$video,2)) 'setwp --file "D:\Videos\Aurora & stars 01.MP4" --monitor 2'
Assert-WallpaperResult ([LiveCommands]::Arguments('pause','',1)) 'app --play false'
Assert-WallpaperResult ([LiveCommands]::Arguments('resume','',0)) 'app --play true'
Assert-WallpaperResult ([LiveCommands]::Arguments('close','',1)) 'closewp --monitor 1'
foreach ($extension in 'mp4','mov','webm','mkv') {
    Assert-WallpaperResult ([LiveCommands]::IsVideo("C:\Movies\星空.$extension")) $true
}
foreach ($invalid in '', 'relative.mp4', 'C:file.mp4', 'C:\test.exe','C:\site.html','\\server\share\file.mp4','C:\file.mp4" --monitor 2 ".mp4','C:\file:stream.mp4') {
    Assert-WallpaperRejection 'apply' $invalid 1
}
foreach ($monitor in 0,-1) { Assert-WallpaperRejection 'close' '' $monitor }
Assert-WallpaperRejection 'quit' '' 0
foreach ($tool in 'C:\Apps\Lively.exe','D:\Tools\livelycu.exe') {
    Assert-WallpaperResult ([LiveCommands]::IsController($tool)) $true
}
foreach ($tool in 'Lively.exe','C:\Other.exe','\\server\share\Lively.exe') {
    Assert-WallpaperResult ([LiveCommands]::IsController($tool)) $false
}
'Wallpaper commands and invalid input checks passed.'
