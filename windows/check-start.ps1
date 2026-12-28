# Opens the app, goes through its pages and takes a picture of each. Fails if the
# app closes, shows no window or notes an error.
param([string] $App, [string] $Pictures)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing, System.Windows.Forms, UIAutomationClient, UIAutomationTypes
New-Item -ItemType Directory -Force $Pictures | Out-Null
$note = "$env:LOCALAPPDATA\Hopdrop\error.txt"
Remove-Item $note -ErrorAction SilentlyContinue
$folder = Split-Path (Resolve-Path $App)
Get-ChildItem $folder -Filter *.pri | ForEach-Object { "$($_.Name) $($_.Length)" }

function Save-Picture($name) {
    $all = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
    $picture = [System.Drawing.Bitmap]::new($all.Width, $all.Height)
    [System.Drawing.Graphics]::FromImage($picture).CopyFromScreen($all.Location, [System.Drawing.Point]::Empty, $all.Size)
    $picture.Save((Join-Path (Resolve-Path $Pictures) "$name.png"))
}

function Stop-Badly($why) {
    Save-Picture 'failed'
    if (Test-Path $note) { Get-Content $note }
    Get-WinEvent -FilterHashtable @{ LogName = 'Application'; Level = 2; StartTime = $began } -ErrorAction SilentlyContinue |
        Select-Object -First 5 | ForEach-Object { $_.Message }
    if (-not $process.HasExited) { $process.Kill() }
    Write-Error $why
}

$began = Get-Date
$process = Start-Process (Resolve-Path $App) -PassThru
$window = $null
foreach ($second in 1..45) {
    Start-Sleep 1
    if ($process.HasExited) { Stop-Badly "The app closed with $($process.ExitCode)" }
    if (Test-Path $note) { Stop-Badly 'The app noted an error' }
    $process.Refresh()
    if ($process.MainWindowHandle -ne 0) { $window = [System.Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle); break }
}
if (-not $window) { Stop-Badly 'No window appeared' }

# The first page is there once the Rust side has answered.
Start-Sleep 8
Save-Picture 'send'
foreach ($page in 'Receive', 'Settings') {
    $wanted = [System.Windows.Automation.AndCondition]::new(
        [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::NameProperty, $page),
        [System.Windows.Automation.PropertyCondition]::new([System.Windows.Automation.AutomationElement]::ControlTypeProperty, [System.Windows.Automation.ControlType]::ListItem))
    $item = $window.FindFirst([System.Windows.Automation.TreeScope]::Descendants, $wanted)
    if (-not $item) { Stop-Badly "$page is missing" }
    $item.GetCurrentPattern([System.Windows.Automation.SelectionItemPattern]::Pattern).Select()
    Start-Sleep 3
    Save-Picture $page.ToLower()
}
if ($process.HasExited) { Stop-Badly "The app closed with $($process.ExitCode)" }
if (Test-Path $note) { Stop-Badly 'The app noted an error' }
$process.Kill()
'The app opens and shows its pages.'
