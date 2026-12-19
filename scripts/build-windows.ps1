[CmdletBinding()]
param([string]$Sdk = $env:ORBIT_WEBVIEW2_SDK, [switch]$AppOnly)
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$base = (Get-Location).Path
$out = Join-Path $base 'target\windows'
$dist = Join-Path $out 'ORBIT'
$net = Join-Path $env:WINDIR 'Microsoft.NET\Framework64\v4.0.30319'
$csc = Join-Path $net 'csc.exe'
New-Item -ItemType Directory -Force -Path $dist | Out-Null
if (!$Sdk) {
    $vswhere = Join-Path ([Environment]::GetFolderPath('ProgramFilesX86')) 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (Test-Path -LiteralPath $vswhere) {
        $vs = & $vswhere -latest -products '*' -property installationPath
        if ($vs) { $Sdk = Join-Path $vs 'Common7\IDE\PrivateAssemblies' }
    }
}
if (!$Sdk) {throw 'Specify -Sdk with the extracted Microsoft.Web.WebView2 SDK directory.'}
$managed = $Sdk
$native = $Sdk
if (Test-Path (Join-Path $Sdk 'lib\net462')) {
    $managed = Join-Path $Sdk 'lib\net462'
    $native = Join-Path $Sdk 'runtimes\win-x64\native'
}
$deps = @('Microsoft.Web.WebView2.Core.dll','Microsoft.Web.WebView2.Wpf.dll')
foreach ($dep in $deps){Copy-Item -LiteralPath (Join-Path $managed $dep) -Destination $dist -Force}
Copy-Item -LiteralPath (Join-Path $native 'WebView2Loader.dll') -Destination $dist -Force
Copy-Item -LiteralPath 'LICENSE','desktop\THIRD-PARTY-NOTICES.txt' -Destination $dist -Force
cargo build --offline --locked --release
if ($LASTEXITCODE) {throw 'Rust build failed'}
Copy-Item -LiteralPath 'target\release\orbit.exe' -Destination "$dist\orbit-engine.exe" -Force
$html = [IO.File]::ReadAllText("$base\desktop\index.html").Replace('/*STYLE*/',[IO.File]::ReadAllText("$base\desktop\style.css")).Replace('/*SCRIPT*/',[IO.File]::ReadAllText("$base\desktop\app.js"))
[IO.File]::WriteAllText("$out\ui.html",$html,[Text.UTF8Encoding]::new($false))
& "$PSScriptRoot\icon.ps1" -Destination "$out\orbit.ico"
$common = @('/nologo','/target:winexe','/optimize+','/platform:x64','/codepage:65001','/win32manifest:desktop\app.manifest', '/r:System.Windows.Forms.dll,System.Drawing.dll',"/win32icon:$out\orbit.ico")
& $csc @common "/out:$dist\Orbit.exe" "/lib:$dist,$net\WPF" '/r:WindowsBase.dll,PresentationCore.dll,PresentationFramework.dll,System.Xaml.dll,System.Web.Extensions.dll,Microsoft.Web.WebView2.Core.dll,Microsoft.Web.WebView2.Wpf.dll' "/resource:$out\ui.html,ui" desktop\OrbitWindow.cs desktop\QuickCleanup.cs desktop\Version.cs
if ($LASTEXITCODE){throw 'Desktop build failed'}
if ($AppOnly){return}
$bundle = "$out\ORBIT-0.3.0-Windows-x64.zip"
$payload = @('Orbit.exe','orbit-engine.exe','WebView2Loader.dll','LICENSE','THIRD-PARTY-NOTICES.txt') + $deps
Compress-Archive -LiteralPath ($payload | ForEach-Object {Join-Path $dist $_}) -DestinationPath $bundle -Force
& $csc @common "/out:$out\ORBIT-Setup-0.3.0-x64.exe" /r:System.IO.Compression.dll,System.IO.Compression.FileSystem.dll,Microsoft.CSharp.dll "/resource:$bundle,orbit.zip" desktop\Setup.cs desktop\Version.cs
if ($LASTEXITCODE){throw 'Setup build failed'}
Get-FileHash -Algorithm SHA256 -LiteralPath $bundle,"$out\ORBIT-Setup-0.3.0-x64.exe" | Format-List Path,Hash

