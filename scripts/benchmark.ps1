param(
    [Parameter(Mandatory)][string]$Path,
    [ValidateRange(1,31)][int]$Repeats = 5
)
$ErrorActionPreference = 'Stop'
$executable = Join-Path $PSScriptRoot '..\target\release\orbit.exe'
if (!(Test-Path -LiteralPath $executable)) { throw 'Run cargo build --release first.' }
$root = (Get-Item -LiteralPath $Path).FullName
$baseline = $null
$times = @{ batch = @(); walk = @() }
# Alternate the order to reduce cache bias. The first pair is excluded.
for ($round = 0; $round -le $Repeats; $round++) {
    $engines = if ($round % 2 -eq 0) { 'batch','walk' } else { 'walk','batch' }
    foreach ($engine in $engines) {
        $report = & $executable --engine $engine --summary $root
        if ($LASTEXITCODE -ne 0 -or $report[0] -notmatch 'FINISHED\s+\w+\s+([0-9.]+) ms$') {
            throw "Incomplete $engine scan. Run ORBIT directly to inspect coverage."
        }
        $ms = [double]::Parse($Matches[1], [cultureinfo]::InvariantCulture)
        $counts = ($report -match '^(Allocated|Unique files|Skipped)') -join [Environment]::NewLine
        if (!$baseline) { $baseline = $counts; Write-Output $baseline }
        if ($counts -ne $baseline) { throw "Coverage or totals changed. No comparison reported.$([Environment]::NewLine)$counts" }
        Write-Output "Run $round  $engine  $ms ms  $($report -match '^Peak working set')"
        if ($round -gt 0) { $times[$engine] += $ms }
    }
}
foreach ($engine in 'batch','walk') {
    $ordered = @($times[$engine] | Sort-Object)
    $median = ($ordered[[math]::Floor(($Repeats-1)/2)] + $ordered[[math]::Floor($Repeats/2)]) / 2
    Write-Output "$engine median of $Repeats runs = $median ms"
}
