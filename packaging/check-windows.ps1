# Runs setup, installs each synth through the launcher's administrator mode, checks that a plugin in
# use is left alone, and photographs the launcher. usage: check-windows.ps1 RELEASE SHOTS
param([string]$release, [string]$shots)
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $shots | Out-Null
$release = Resolve-Path $release
$catalog = Get-Content "$release/catalog.json" | ConvertFrom-Json
$exe = "$env:ProgramFiles\Supernova Synths\Supernova Synths.exe"
$vst3 = "$env:CommonProgramFiles\VST3"
function Expect($ok, $what) { if (-not $ok) { throw "FAILED: $what" }; Write-Host "ok: $what" }
function Run($file, $arguments) { (Start-Process $file $arguments -Wait -PassThru).ExitCode }

Expect ((Run "$release/Supernova-Synths-Setup.exe" '/S') -eq 0) 'setup runs'
Expect (Test-Path $exe) 'launcher is in Program Files'
Start-Sleep 5
Get-Process 'Supernova Synths' -ErrorAction SilentlyContinue | Stop-Process -Force

$parts = @('--apply')
foreach ($s in $catalog.synths) { $parts += "install $($s.name) $($s.windows.sha256) `"$release\$($s.windows.file)`"" }
Expect ((Run $exe ($parts -join ' ')) -eq 0) 'all synths install together'
foreach ($s in $catalog.synths) { Expect (Test-Path "$vst3\$($s.name).vst3\Contents\x86_64-win\$($s.name).vst3") "$($s.name) is in the VST3 folder" }

Add-Type -Namespace W -Name K -MemberDefinition '[DllImport("kernel32", CharSet=CharSet.Unicode, SetLastError=true)] public static extern IntPtr LoadLibrary(string p); [DllImport("kernel32")] public static extern bool FreeLibrary(IntPtr h);'
foreach ($s in $catalog.synths) {
    $h = [W.K]::LoadLibrary("$vst3\$($s.name).vst3\Contents\x86_64-win\$($s.name).vst3")
    Expect ($h -ne [IntPtr]::Zero) "$($s.name) loads"
    if ($s -ne $catalog.synths[0]) { [W.K]::FreeLibrary($h) | Out-Null } else { $held = $h }
}
$name = $catalog.synths[0].name
$one = "--apply install $name $($catalog.synths[0].windows.sha256) `"$release\$($catalog.synths[0].windows.file)`""
Expect ((Run $exe $one) -eq 1) "$name is refused while in use"
Expect ((Run $exe "--apply remove $name") -eq 1) "$name is not removed while in use"
Expect (Test-Path "$vst3\$name.vst3\Contents\x86_64-win\$name.vst3") "$name is still whole"
[W.K]::FreeLibrary($held) | Out-Null
Expect ((Run $exe $one) -eq 0) "$name updates once free"
Expect ((Get-ChildItem $vst3 | Where-Object Name -NotLike '*.vst3').Count -eq 0) 'nothing is left behind'

# This machine has no graphics card, so borrow Mesa's software OpenGL for the photograph
$mesa = (Invoke-RestMethod 'https://api.github.com/repos/pal1000/mesa-dist-win/releases/latest').assets | Where-Object name -Like '*release-msvc.7z' | Select-Object -First 1
Invoke-WebRequest $mesa.browser_download_url -OutFile mesa.7z
7z x mesa.7z -omesa -y | Out-Null
Copy-Item mesa/x64/*.dll (Split-Path $exe)
# Setup reopens the launcher, as it does after an update
Expect ((Run "$release/Supernova-Synths-Setup.exe" '/S') -eq 0) 'setup runs over an older copy'
Start-Sleep 15
Expect (Get-Process 'Supernova Synths' -ErrorAction SilentlyContinue) 'launcher reopens after setup'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
$b = [System.Windows.Forms.Screen]::PrimaryScreen.Bounds
$shot = New-Object System.Drawing.Bitmap $b.Width, $b.Height
[System.Drawing.Graphics]::FromImage($shot).CopyFromScreen($b.Location, [System.Drawing.Point]::Empty, $b.Size)
$shot.Save("$PWD\$shots\launcher.png")
Expect (Get-Process 'Supernova Synths' -ErrorAction SilentlyContinue) 'launcher stays open'
Get-Process 'Supernova Synths' | Stop-Process -Force
