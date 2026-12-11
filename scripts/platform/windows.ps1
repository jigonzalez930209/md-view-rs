# Automated Windows platform checks for MD View (see docs/release-checks.md).
# Run by .github/workflows/platform-checks.yml on a hosted runner with an interactive desktop.
#
# Usage: windows.ps1 -Msi <path> -Fixtures <dir> -Out <dir> -Version <x.y.z>
# Hard checks fail the job; soft checks (keyboard input through SendKeys) only warn.
param(
  [Parameter(Mandatory)] [string] $Msi,
  [Parameter(Mandatory)] [string] $Fixtures,
  [Parameter(Mandatory)] [string] $Out,
  [Parameter(Mandatory)] [string] $Version,
  # Software OpenGL DLLs (Mesa) copied next to the exe on a runner without a GPU.
  [string] $GlDir = ''
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$shell = New-Object -ComObject WScript.Shell
New-Item -ItemType Directory -Force $Out, "$Out\shots", "$Out\logs" | Out-Null
$results = [System.Collections.Generic.List[object]]::new()

function Record([string] $Name, [bool] $Ok, [string] $Detail = '', [switch] $Soft) {
  $status = if ($Ok) { 'PASS' } elseif ($Soft) { 'WARN' } else { 'FAIL' }
  $results.Add([pscustomobject]@{ Check = $Name; Status = $status; Detail = $Detail })
  Write-Host "[$status] $Name $Detail"
}

function Shot([string] $Name) {
  $bounds = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
  $bitmap = New-Object System.Drawing.Bitmap $bounds.Width, $bounds.Height
  $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
  $graphics.CopyFromScreen($bounds.Location, [System.Drawing.Point]::Empty, $bounds.Size)
  $bitmap.Save("$Out\shots\$Name.png", [System.Drawing.Imaging.ImageFormat]::Png)
  $graphics.Dispose(); $bitmap.Dispose()
}

# Start the app with its own log directory; returns the process.
function Launch([string] $Tag, [string[]] $Arguments = @(), [hashtable] $Env = @{}) {
  $logs = "$Out\logs\$Tag"
  New-Item -ItemType Directory -Force $logs | Out-Null
  $env:MDVIEW_LOG_DIR = $logs
  foreach ($key in $Env.Keys) { Set-Item "env:$key" $Env[$key] }
  $quoted = $Arguments | ForEach-Object { '"' + $_ + '"' }
  $process = if ($quoted) { Start-Process $script:Exe -ArgumentList $quoted -PassThru } else { Start-Process $script:Exe -PassThru }
  foreach ($key in $Env.Keys) { Remove-Item "env:$key" }
  return $process
}

function LogText([string] $Tag) {
  Get-ChildItem "$Out\logs\$Tag" -File -ErrorAction SilentlyContinue |
    ForEach-Object { Get-Content $_.FullName -Raw -Encoding utf8 } | Out-String
}

function WaitLog([string] $Tag, [string] $Pattern, [int] $Seconds = 30) {
  $deadline = (Get-Date).AddSeconds($Seconds)
  while ((Get-Date) -lt $deadline) {
    if ((LogText $Tag) -match $Pattern) { return $true }
    Start-Sleep -Milliseconds 300
  }
  return $false
}

function Focus($Process) {
  for ($i = 0; $i -lt 20; $i++) {
    if ($shell.AppActivate($Process.Id)) { Start-Sleep -Milliseconds 400; return $true }
    Start-Sleep -Milliseconds 300
  }
  return $false
}

function Keys([string] $Keys) { [System.Windows.Forms.SendKeys]::SendWait($Keys); Start-Sleep -Milliseconds 500 }

function Stop($Process) {
  if ($Process -and -not $Process.HasExited) { Stop-Process -Id $Process.Id -Force }
  # A second instance would forward its paths to a leftover primary instead of starting.
  Get-Process mdview -ErrorAction SilentlyContinue | Stop-Process -Force
  Start-Sleep -Seconds 1
}

$accented = Join-Path $Fixtures 'Carpeta con espacios\Ñandú ácido.md'
$source = Join-Path $Fixtures 'Carpeta con espacios\código fuente.rs'
$large = Join-Path $Fixtures 'large.md'
$mixed = Join-Path $Fixtures 'mixed-eol.md'

# --- Install (per-user MSI) and file association -------------------------------------------
$install = Start-Process msiexec -ArgumentList '/i', "`"$Msi`"", '/qn', '/l*v', "`"$Out\msi-install.log`"" -Wait -PassThru
Record 'MSI installs per-user without elevation' ($install.ExitCode -eq 0) "exit=$($install.ExitCode)"
$script:Exe = Get-ChildItem "$env:LOCALAPPDATA\Programs", $env:ProgramFiles, ${env:ProgramFiles(x86)} -Recurse -Filter mdview.exe -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -like '*MD View*' } | Select-Object -First 1 -ExpandProperty FullName
Record 'mdview.exe is installed' ([bool] $script:Exe) "$script:Exe"
Record 'installs under %LOCALAPPDATA%\Programs' ($script:Exe -like "$env:LOCALAPPDATA\Programs\*") "$script:Exe"
if (-not $script:Exe) { $results | Format-Table | Out-String | Write-Host; exit 1 }

$glFiles = @()
if ($GlDir) {
  # Before any software OpenGL is installed, this runner is a machine without OpenGL 2.
  $app = Launch 'nogl' @($accented)
  $fellBack = WaitLog 'nogl' 'renderer=wgpu' 60
  Start-Sleep -Seconds 3
  Record 'starts without OpenGL 2 (Direct3D fallback)' ($fellBack -and -not $app.HasExited) ''
  Shot '00-without-opengl'
  Stop $app

  $glFiles = Get-ChildItem $GlDir -Filter *.dll | Where-Object Name -match '^(opengl32|libgallium_wgl|libglapi|dxil)\.dll$'
  $glFiles | Copy-Item -Destination (Split-Path $script:Exe)
  Record 'software OpenGL installed next to the exe' ($glFiles.Count -gt 0) (($glFiles.Name) -join ', ')
}

$progId = (Get-ItemProperty 'HKCU:\Software\Classes\.md' -ErrorAction SilentlyContinue).'(default)'
$command = (Get-ItemProperty 'HKCU:\Software\Classes\MDView.Markdown\shell\open\command' -ErrorAction SilentlyContinue).'(default)'
Record '.md is associated with MDView.Markdown' ($progId -eq 'MDView.Markdown') "$progId"
Record 'open command points at the installed exe' ($command -like "*$script:Exe*") "$command"

$versionOut = "$Out\version.txt"
Start-Process $script:Exe -ArgumentList '--version' -RedirectStandardOutput $versionOut -Wait -NoNewWindow
$printed = (Get-Content $versionOut -Raw -ErrorAction SilentlyContinue).Trim()
Record '--version prints the release version' ($printed -match [regex]::Escape($Version)) "$printed"

# --- Paths with spaces and accents ---------------------------------------------------------
$app = Launch 'accented' @($accented)
Record 'opens a Markdown file with spaces and accents' (WaitLog 'accented' 'file open path=.*Ñandú ácido\.md') ''
Start-Sleep -Seconds 2; Shot '01-accented-markdown'
Stop $app

# --- Double-click through the association --------------------------------------------------
$env:MDVIEW_LOG_DIR = "$Out\logs\association"
New-Item -ItemType Directory -Force $env:MDVIEW_LOG_DIR | Out-Null
try { Start-Process $accented } catch { Write-Host "shell open failed: $_" }   # ShellExecute, like a double-click
Record 'opening a .md through the shell starts MD View' (WaitLog 'association' 'file open path=.*Ñandú') ''
Start-Sleep -Seconds 2; Shot '02-association'
Remove-Item env:MDVIEW_LOG_DIR
Stop $null

# --- Keyboard shortcuts (soft: SendKeys needs the window in front) --------------------------
$app = Launch 'shortcuts' @($source)
$opened = WaitLog 'shortcuts' 'file open path=.*código fuente\.rs'
Record 'opens a Rust file with spaces and accents' $opened ''
if ($opened -and (Focus $app)) {
  Keys '^{END}'; Keys '{ENTER}// edited by platform check'; Keys '^s'
  $saved = (WaitLog 'shortcuts' 'file save path=.*código fuente\.rs' 10) -and
    ((Get-Content $source -Raw -Encoding utf8) -match 'edited by platform check')
  Record 'Ctrl+S saves the edit to disk' $saved '' -Soft
  Keys '^f'; Start-Sleep -Seconds 1; Shot '03-ctrl-f'; Keys '{ESC}'
  Keys '^n'; Start-Sleep -Seconds 1; Shot '04-ctrl-n'
} else {
  Record 'window can be focused for keyboard input' $false '' -Soft
}
Stop $app

# Unsaved changes: a fresh window, so no find bar or new tab holds the keyboard.
$app = Launch 'quit' @($source)
if ((WaitLog 'quit' 'file open path=.*código fuente\.rs') -and (Focus $app)) {
  Keys '^{END}'; Keys '{ENTER}// unsaved'; Keys '^q'
  $prompt = WaitLog 'quit' 'close requested dirty=true' 10
  Start-Sleep -Seconds 1; Shot '05-ctrl-q-unsaved-prompt'
  Record 'Ctrl+Q with unsaved changes asks first' ($prompt -and -not $app.HasExited) '' -Soft
} else {
  Record 'window can be focused for keyboard input' $false '' -Soft
}
Stop $app

# --- Large file ------------------------------------------------------------------------------
$app = Launch 'large' @($large)
$loaded = WaitLog 'large' 'large file loaded path=.*large\.md bytes=\d+ lines=22000[01]' 180
Record 'loads the 10.5 MB / 220k-line file' $loaded ((LogText 'large') -split "`n" | Select-String 'large file loaded' | Select-Object -First 1)
Start-Sleep -Seconds 2; Shot '06-large-file'
if ($loaded -and (Focus $app)) {
  Keys '^{END}'; Keys '{ENTER}tail edit'; Keys '^s'
  $saved = WaitLog 'large' 'file save path=.*large\.md' 60
  $tail = Get-Content $large -Tail 2 -Encoding utf8
  Record 'saves the edited large file readably' ($saved -and ($tail -join "`n") -match 'tail edit') '' -Soft
}
Stop $app

# --- Mixed line endings survive an open and save without edits -----------------------------
$before = [System.IO.File]::ReadAllBytes($mixed)
$app = Launch 'mixed' @($mixed)
if ((WaitLog 'mixed' 'file open path=.*mixed-eol\.md') -and (Focus $app)) { Keys '^s'; Start-Sleep -Seconds 2 }
Stop $app
$after = [System.IO.File]::ReadAllBytes($mixed)
Record 'mixed CRLF/LF/CR file is unchanged' ([Convert]::ToBase64String($before) -eq [Convert]::ToBase64String($after)) ''

# --- Update check and download from a local manifest -----------------------------------------
$server = Start-Process python -ArgumentList '-m', 'http.server', '8765', '--bind', '127.0.0.1', '--directory', "`"$Fixtures\update`"" -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 2
$app = Launch 'update' @() @{ MDVIEW_UPDATE_MANIFEST = 'http://127.0.0.1:8765/latest.json' }
$found = WaitLog 'update' 'automatic update: downloading 99\.0\.0 MD-View-99\.0\.0-windows-x86_64\.msi' 60
Start-Sleep -Seconds 5
$failed = (LogText 'update') -match 'automatic update (check|download) failed'
Record 'finds the update and picks the MSI' $found ''
Record 'downloads and verifies the update' ($found -and -not $failed) ''
Shot '07-update-dialog'
Stop $app
Stop-Process -Id $server.Id -Force -ErrorAction SilentlyContinue

# --- Uninstall leaves nothing behind ---------------------------------------------------------
$glFiles | ForEach-Object { Remove-Item (Join-Path (Split-Path $script:Exe) $_.Name) -ErrorAction SilentlyContinue }
$uninstall = Start-Process msiexec -ArgumentList '/x', "`"$Msi`"", '/qn', '/l*v', "`"$Out\msi-uninstall.log`"" -Wait -PassThru
Record 'MSI uninstalls' ($uninstall.ExitCode -eq 0) "exit=$($uninstall.ExitCode)"
Record 'uninstall removes the exe' (-not (Test-Path $script:Exe)) ''
Record 'uninstall removes the .md association' (-not (Test-Path 'HKCU:\Software\Classes\MDView.Markdown')) ''

# --- Summary ---------------------------------------------------------------------------------
$table = "| Check | Result | Detail |`n|---|---|---|`n" +
  (($results | ForEach-Object { "| $($_.Check) | $($_.Status) | $($_.Detail -replace '\|', '/') |" }) -join "`n")
$table | Set-Content "$Out\summary.md" -Encoding utf8
if ($env:GITHUB_STEP_SUMMARY) { "## Windows`n`n$table`n" | Add-Content $env:GITHUB_STEP_SUMMARY -Encoding utf8 }
if ($results | Where-Object Status -eq 'FAIL') { exit 1 }
