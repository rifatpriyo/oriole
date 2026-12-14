# Measures how much memory oriole uses, service by service, for the figures on
# the website. It only reads: it never stops, suspends or changes a process, and
# it needs no administrator rights. Windows PowerShell 5.1 or PowerShell 7.
#
#   powershell -ExecutionPolicy Bypass -File scripts/measure-memory.ps1 -State awake
#
# How to measure:
#
#   1. Quit the desktop apps you aren't measuring. Open oriole, open every
#      service and sign in.
#   2. Leave oriole on Settings, so no service is in view, for 5 minutes. Then
#      run this script with -State awake.
#   3. In Settings, Sleep to save memory, choose every service and After 5
#      minutes. Stay on Settings for 6 minutes. Run it with -State asleep.
#   4. Optional: quit oriole, start the desktop apps, sign in and wait 5
#      minutes. Run it with -Desktop.
#   5. Each run ends with a piece of JSON. Merge the pieces and paste the result
#      as "measured" in site/index.html, with its "date" and "pc".
#
# The numbers are private working sets, as in Task Manager's Memory column.

param(
  # What the services were doing. It only decides the name of the JSON field.
  [ValidateSet('awake', 'asleep')]
  [string]$State = 'awake',
  # Also measure the desktop apps that are running.
  [switch]$Desktop
)

$ErrorActionPreference = 'Stop'

# Where oriole keeps its data: src-tauri/tauri.conf.json has the identifier.
# Each service has the folder profiles\svc-<id> (services.rs and profile.rs), and
# oriole's own window uses EBWebView beside them.
$data = Join-Path $env:LOCALAPPDATA 'app.oriole'
$itself = 'oriole itself'
$other = 'Other WebView2 (not counted)'

# The services the website compares. Others are in the table but not in the JSON.
$compared = 'whatsapp', 'discord', 'teams', 'slack', 'outlook'

# The desktop apps, by the name of their program. WhatsApp's has changed between
# versions and wasn't checked, so it is found by its Store package's folder.
$programs = @{
  'Discord.exe'  = 'discord'
  'slack.exe'    = 'slack'
  'ms-teams.exe' = 'teams'
  'olk.exe'      = 'outlook'
}
$whatsappPackage = '*\WindowsApps\*.WhatsAppDesktop_*'

# ------------------------------------------------------------------ processes
$processes = @{}
Get-CimInstance Win32_Process -Property Name, ProcessId, ParentProcessId, CommandLine, ExecutablePath, CreationDate |
  ForEach-Object { $processes[[int]$_.ProcessId] = $_ }

# Windows reuses process numbers, so a parent must be older than its child.
function Get-Parent($process) {
  $parent = $processes[[int]$process.ParentProcessId]
  if (-not $parent -or $parent.ProcessId -eq $process.ProcessId) { return $null }
  if ($parent.CreationDate -and $process.CreationDate -and $parent.CreationDate -gt $process.CreationDate) { return $null }
  return $parent
}

# The --user-data-dir on a command line. The quotes can be around the whole
# argument, around the path, or missing.
function Get-DataFolder($process) {
  $line = $process.CommandLine
  if (-not $line) { return $null }
  if ($line -match '"--user-data-dir=([^"]+)"') { return $Matches[1] }
  if ($line -match '--user-data-dir="([^"]+)"') { return $Matches[1] }
  if ($line -match '--user-data-dir=(\S+)') { return $Matches[1] }
  return $null
}

# A WebView2 browser process names its folder. The page, graphics and utility
# processes under it belong to the same folder.
function Get-OwningFolder($process) {
  $at = $process
  while ($at -and $at.Name -eq 'msedgewebview2.exe') {
    $folder = Get-DataFolder $at
    if ($folder) { return $folder }
    $at = Get-Parent $at
  }
  return $null
}

function Get-Group($folder) {
  if (-not $folder) { return $other }
  $path = $folder.Replace('/', '\').TrimEnd('\')
  $root = "$data\"
  if (-not $path.StartsWith($root, [StringComparison]::OrdinalIgnoreCase)) { return $other }
  $inside = $path.Substring($root.Length)
  if ($inside -match '^profiles\\svc-([A-Za-z0-9_-]+)(\\|$)') { return $Matches[1].ToLowerInvariant() }
  if ($inside -match '^EBWebView(\\|$)') { return $itself }
  return $other
}

# The desktop app a process belongs to: its own program, or a WebView2 process
# that it started. Nothing else counts, such as a browser it opened a link in.
function Get-DesktopApp($process) {
  $at = $process
  while ($at) {
    if ($programs.ContainsKey($at.Name)) { return $programs[$at.Name] }
    if ($at.ExecutablePath -like $whatsappPackage) { return 'whatsapp' }
    if ($at.Name -ne 'msedgewebview2.exe') { return $null }
    $at = Get-Parent $at
  }
  return $null
}

# --------------------------------------------------------------------- memory
# Private working set by process number, in bytes.
function Get-PrivateMemory {
  $memory = @{}
  try {
    # A process that ends while this runs gives an error that doesn't matter.
    $samples = (Get-Counter '\Process(*)\ID Process', '\Process(*)\Working Set - Private' -ErrorAction SilentlyContinue).CounterSamples
    $ids = @{}
    $sizes = @{}
    foreach ($sample in $samples) {
      if ($sample.Path -notmatch '\\process\((.+)\)\\(.+)$') { continue }
      $instance, $counter = $Matches[1], $Matches[2]
      if ($counter -eq 'id process') { $ids[$instance] = [int]$sample.CookedValue } else { $sizes[$instance] = $sample.CookedValue }
    }
    foreach ($instance in $ids.Keys) {
      if ($instance -ne '_total' -and $sizes.ContainsKey($instance)) { $memory[$ids[$instance]] = $sizes[$instance] }
    }
  } catch { $memory = @{} }
  if ($memory.Count -eq 0) {
    # Get-Counter wants the counters' names in Windows' own language. This class
    # has the same numbers under one name everywhere.
    Get-CimInstance Win32_PerfRawData_PerfProc_Process -Property Name, IDProcess, WorkingSetPrivate |
      Where-Object { $_.Name -ne '_Total' } |
      ForEach-Object { $memory[[int]$_.IDProcess] = [double]$_.WorkingSetPrivate }
  }
  return $memory
}

$memory = Get-PrivateMemory
if ($memory.Count -eq 0) { throw 'Windows gave no memory figures.' }

$groups = [ordered]@{}
function Add-To($table, $name, $process) {
  if (-not $table.Contains($name)) { $table[$name] = [pscustomobject]@{ Count = 0; Bytes = 0.0 } }
  $table[$name].Count += 1
  if ($memory.ContainsKey([int]$process.ProcessId)) { $table[$name].Bytes += $memory[[int]$process.ProcessId] }
}

$desktopApps = [ordered]@{}
foreach ($process in $processes.Values) {
  if ($process.Name -eq 'oriole.exe') {
    Add-To $groups $itself $process
    continue
  }
  if ($Desktop) {
    $app = Get-DesktopApp $process
    if ($app) {
      Add-To $desktopApps $app $process
      continue
    }
  }
  if ($process.Name -eq 'msedgewebview2.exe') { Add-To $groups (Get-Group (Get-OwningFolder $process)) $process }
}

$running = $groups.Contains($itself)
if (-not $running -and -not $Desktop) { throw 'oriole is not running. Open it first, or use -Desktop to measure only the desktop apps.' }

# --------------------------------------------------------------------- output
# Task Manager counts 1024 KB to the MB, and so does this.
function ConvertTo-Mb($bytes) { [int][Math]::Round($bytes / 1MB) }

function Show-Group($title, $table) {
  Write-Output ''
  Write-Output $title
  $table.Keys | Sort-Object | ForEach-Object {
    [pscustomobject]@{ Name = $_; Processes = $table[$_].Count; 'Memory (MB)' = ConvertTo-Mb $table[$_].Bytes }
  } | Format-Table -AutoSize | Out-String | ForEach-Object { $_.TrimEnd() }
}

if ($running) {
  Show-Group "oriole, with its services $State" $groups
  $total = 0.0
  foreach ($name in $groups.Keys) { if ($name -ne $other) { $total += $groups[$name].Bytes } }
  Write-Output "In all: $(ConvertTo-Mb $total) MB"
}
if ($Desktop) {
  if ($desktopApps.Count) { Show-Group 'Desktop apps' $desktopApps } else { Write-Output 'None of the desktop apps is running.' }
}

# "Core i5-1235U, 16 GB, Windows 11 24H2"
$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
$cpu = ($cpu -replace '\((R|TM)\)', '' -replace '\d+th Gen ', '' -replace 'Intel |AMD ', '' -replace ' (CPU )?@.*$', '' -replace ' with .*$', '' -replace '\s+', ' ').Trim()
$ram = [Math]::Round((Get-CimInstance Win32_PhysicalMemory | Measure-Object Capacity -Sum).Sum / 1GB)
$windows = (Get-CimInstance Win32_OperatingSystem).Caption -replace '^Microsoft ', '' -replace ' (Pro|Home|Education|Enterprise).*$', ''
$release = (Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion').DisplayVersion

# Only what this run measured, in the shape that site/assets/js/memory-model.js reads.
$measured = [ordered]@{
  date = (Get-Date).ToString('yyyy-MM-dd', [Globalization.CultureInfo]::InvariantCulture)
  pc   = "$cpu, $ram GB, $windows $release".Trim()
}
if ($running) {
  # oriole itself does the same in both runs. One figure is enough, so it comes
  # from the first.
  if ($State -eq 'awake') { $measured.orioleItselfMb = ConvertTo-Mb $groups[$itself].Bytes }
  $services = [ordered]@{}
  foreach ($id in $compared) {
    if ($groups.Contains($id)) { $services[$id] = [ordered]@{ "${State}Mb" = ConvertTo-Mb $groups[$id].Bytes } }
  }
  if ($services.Count) { $measured.services = $services }
}
if ($Desktop -and $desktopApps.Count) {
  $apps = [ordered]@{}
  foreach ($id in $compared) { if ($desktopApps.Contains($id)) { $apps[$id] = ConvertTo-Mb $desktopApps[$id].Bytes } }
  $measured.desktop = $apps
}

Write-Output ''
Write-Output 'For "measured" in site/index.html:'
Write-Output ($measured | ConvertTo-Json -Depth 4)
