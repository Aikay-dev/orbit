$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
$dist = Join-Path (Get-Location) 'target\windows'
$smoke = Join-Path $dist ('check-' + [Guid]::NewGuid().ToString('N'))
Expand-Archive -LiteralPath "$dist\ORBIT-0.2.0-Windows-x64.zip" -DestinationPath $smoke
function Invoke-OrbitCheck([string]$File, [string]$Argument) {
    $p = Start-Process -FilePath $File -ArgumentList $Argument -PassThru -WindowStyle Hidden -RedirectStandardError "$smoke\stderr.txt"
    if (!$p.WaitForExit(60000)) { $p.Kill(); throw "Timed out testing $File" }
    if ($p.ExitCode -ne 0) {
        Get-Content -LiteralPath "$smoke\stderr.txt","$smoke\smoke-test.log" -ErrorAction SilentlyContinue
        throw "$File failed with $($p.ExitCode)"
    }
}
Invoke-OrbitCheck "$dist\ORBIT-Setup-0.2.0-x64.exe" '--verify'
Invoke-OrbitCheck "$smoke\Orbit.exe" '--smoke'
if ((Get-Content -LiteralPath "$smoke\smoke-test.log" -Tail 1) -ne 'pass') { throw 'No completed UI check' }
Write-Output "Installer payload and portable desktop checks passed. Test outputs in $smoke"
