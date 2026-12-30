# Tests the finished installer as a person would use it. It installs the app, changes one setting,
# saves it, compares the file, and uninstalls the app again.
#
# The published app has no test driver in it, so the window is read like a screen reader does. The app gets
# invented settings and a stand-in for komorebic, which only counts for programs that this script starts.
param(
    # The installer to test
    [Parameter(Mandatory)] [string] $Installer,
    # The stand-in for komorebic
    [Parameter(Mandatory)] [string] $Komorebic,
    # The invented settings. They are copied and never changed
    [Parameter(Mandatory)] [string] $Settings,
    # The library that has to be in the list of licences
    [string] $Library = 'jsonc-parser',
    # How long to wait for each step
    [int] $TimeoutSeconds = 60
)

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$installFolder = Join-Path $env:LOCALAPPDATA 'Dapple'
$program = Join-Path $installFolder 'dapple.exe'
$folder = Join-Path ([IO.Path]::GetTempPath()) "dapple-installer-$PID"
$file = Join-Path $folder 'komorebi.json'

# Waits until a condition is true and returns its value
function Wait-Until([string] $What, [scriptblock] $Condition) {
    $end = (Get-Date).AddSeconds($TimeoutSeconds)
    while ((Get-Date) -lt $end) {
        $value = & $Condition
        if ($value) { return $value }
        Start-Sleep -Milliseconds 250
    }
    throw "Waited $TimeoutSeconds seconds, but $What."
}

# Returns the running processes of the installed app
function Get-App { Get-Process -Name 'dapple' -ErrorAction Ignore | Where-Object Path -EQ $program }

# Returns the window of the app
function Get-AppWindow {
    $title = [Windows.Automation.PropertyCondition]::new([Windows.Automation.AutomationElement]::NameProperty, 'Dapple')
    $windows = [Windows.Automation.AutomationElement]::RootElement.FindAll([Windows.Automation.TreeScope]::Children, $title)
    $windows | Where-Object { $_.Current.ProcessId -in @(Get-App).Id } | Select-Object -First 1
}

# Returns the first element whose name matches and that can do what is asked for
function Get-Element([Windows.Automation.AutomationElement] $Window, [string] $Name, [Windows.Automation.AutomationPattern] $Pattern) {
    $all = [Windows.Automation.Condition]::TrueCondition
    foreach ($element in $Window.FindAll([Windows.Automation.TreeScope]::Descendants, $all)) {
        $found = $null
        if ($element.Current.Name -match $Name -and (-not $Pattern -or $element.TryGetCurrentPattern($Pattern, [ref] $found))) {
            return $element
        }
    }
}

# Presses a button once it is there
function Invoke-Button([Windows.Automation.AutomationElement] $Window, [string] $Name) {
    $pattern = [Windows.Automation.InvokePattern]::Pattern
    $button = Wait-Until "the window has no button '$Name'" { Get-Element $Window $Name $pattern }
    $button.GetCurrentPattern($pattern).Invoke()
}

if (Test-Path $installFolder) { throw 'Dapple is already installed here. Uninstall it before this test.' }

New-Item -ItemType Directory $folder | Out-Null
Copy-Item $Settings $file
Copy-Item $Komorebic (Join-Path $folder 'komorebic.exe')
$original = [IO.File]::ReadAllText($file)

$setup = Start-Process -FilePath $Installer -ArgumentList '/S' -Wait -PassThru
if ($setup.ExitCode -ne 0) { throw "The installer ended with code $($setup.ExitCode)." }
if (-not (Test-Path $program)) { throw 'The installer did not install the app.' }
if (-not (Select-String -Quiet $Library (Join-Path $installFolder 'licenses.txt'))) { throw 'The licences of the libraries are missing.' }
Write-Output 'Installed'

$before = $env:PATH, $env:KOMOREBI_CONFIG_HOME
try {
    $env:PATH = "$folder;$env:PATH"
    $env:KOMOREBI_CONFIG_HOME = $folder
    $start = Get-Date
    Start-Process $program

    $window = Wait-Until 'the app did not open' { Get-AppWindow }
    # Nothing is changed before it is sure that these are the invented settings
    Wait-Until 'the window did not show the invented settings' { Get-Element $window ([regex]::Escape($file)) } | Out-Null
    Write-Output "The window shows the settings after $([math]::Round(((Get-Date) - $start).TotalSeconds, 1)) seconds"

    Invoke-Button $window '^Transparency$'
    $switch = [Windows.Automation.TogglePattern]::Pattern
    $field = Wait-Until 'the page has no switch for transparency' { Get-Element $window '^Transparency$' $switch }
    $field.GetCurrentPattern($switch).Toggle()
    Wait-Until 'the change was not counted' { Get-Element $window '^Review 1 change$' } | Out-Null
    if ([IO.File]::ReadAllText($file) -cne $original) { throw 'The file changed before it was saved.' }

    Invoke-Button $window '^Save$'
    $expected = $original.Replace('"transparency": true', '"transparency": false')
    if ($expected -ceq $original) { throw 'The invented settings have no transparency that is on.' }
    Wait-Until 'the file did not get exactly this change' { [IO.File]::ReadAllText($file) -ceq $expected } | Out-Null
    Write-Output 'Saved. Only the changed setting differs in the file'
}
finally {
    $env:PATH, $env:KOMOREBI_CONFIG_HOME = $before
    Get-App | Stop-Process
    Wait-Until 'the app did not end' { -not (Get-App) } | Out-Null
    Start-Process -FilePath (Join-Path $installFolder 'uninstall.exe') -ArgumentList '/S' -Wait
    Remove-Item $folder -Recurse
}

Wait-Until 'the uninstaller left the folder of the app' { -not (Test-Path $installFolder) } | Out-Null
Write-Output 'Uninstalled. Nothing is left in the folder of the app'
