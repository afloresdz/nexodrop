# EXPERIMENTO: ¿acepta Windows el paquete con un certificado que nace en la compilación, y dónde tiene que estar?
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
"UAC: $((Get-ItemProperty HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System).EnableLUA)"
Set-Location "$PSScriptRoot\.."
(Get-ComputerInfo -Property OsName, OsBuildNumber, OsArchitecture | Format-List | Out-String).Trim()
"quién: $(whoami), sesión $((Get-Process -Id $PID).SessionId), interactiva $([Environment]::UserInteractive), administrador $(([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators'))"
$app = "$env:LOCALAPPDATA\NexoDrop"
New-Item -ItemType Directory -Force "$app\compartir" | Out-Null
Copy-Item pruebas\windows\target\debug\destino.exe "$app\nexo-desktop.exe"
Copy-Item ..\src-tauri\icons\128x128.png "$app\compartir\logo.png"
& pwsh -NoProfile -File windows\hacer.ps1 0.1.6 "$app\compartir" | Select-Object -Last 3
"claves que quedan: $(@(Get-ChildItem Cert:\CurrentUser\My | Where-Object Subject -eq 'CN=NexoDrop').Count)"
$c = Import-Certificate "$app\compartir\NexoDrop.cer" -CertStoreLocation Cert:\LocalMachine\TrustedPeople
Add-AppxPackage -Path "$app\compartir\NexoDrop.msix" -ExternalLocation $app
Remove-Item "Cert:\LocalMachine\TrustedPeople\$($c.Thumbprint)"
Get-AppxPackage NexoDrop.Compartir | Format-List PackageFullName, InstallLocation, SignatureKind, Status
"confianza que queda: $(@(Get-ChildItem Cert:\LocalMachine\TrustedPeople).Count)"
# El asistente de bienvenida tapa la pantalla en la máquina de Windows 11.
Get-Process | Where-Object { $_.ProcessName -in 'WWAHost', 'CloudExperienceHostBroker', 'SystemPropertiesPerformance', 'UserOOBEBroker', 'WebExperienceHostApp', 'msedgewebview2' -or $_.MainWindowTitle -eq 'Microsoft account' } | ForEach-Object { "cierra $($_.ProcessName)"; Stop-Process $_ -Force }
Start-Sleep 2
$archivo = "$env:USERPROFILE\Documents\prueba compartir.txt"
'hola' | Set-Content $archivo
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
Add-Type -Namespace Raton -Name Api -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y); [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e);'
function Pulsar($x, $y) { [Raton.Api]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 200; [Raton.Api]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80; [Raton.Api]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero) }
function Foto($nombre) {
  $s = [Windows.Forms.SystemInformation]::VirtualScreen
  $b = New-Object Drawing.Bitmap $s.Width, $s.Height
  [Drawing.Graphics]::FromImage($b).CopyFromScreen($s.Location, [Drawing.Point]::Empty, $s.Size)
  $c = New-Object Drawing.Bitmap $b, ([int]($s.Width * .6)), ([int]($s.Height * .6))
  $m = New-Object IO.MemoryStream; $c.Save($m, [Drawing.Imaging.ImageFormat]::Jpeg)
  "FOTO $nombre $([Convert]::ToBase64String($m.ToArray()))"
}
foreach ($que in $archivo, 'https://example.com/a', 'Un texto suelto') {
  "-- $que"
  foreach ($modo in 'limitado', 'normal') {
  "- $modo"
  Set-Content origen.cmd "@`"$PWD\pruebas\windows\target\debug\origen.exe`" `"$que`" > `"$PWD\origen.log`" 2>&1"
  if ($modo -eq 'normal') { Start-Process -WindowStyle Hidden origen.cmd } else { runas /trustlevel:0x20000 "cmd /c start /min $PWD\origen.cmd" }
  Start-Sleep 3; Pulsar 300 300; Start-Sleep 5
  Foto "menu"
  powershell -NoProfile -File pruebas\elegir.ps1 -Segundos 8 | Select-Object -First 14 | ForEach-Object { $_.Substring(0, [Math]::Min(400, $_.Length)) }
  Start-Sleep 4
  Foto "despues"
  Get-Content origen.log
  Get-Process origen -ErrorAction SilentlyContinue | Stop-Process -Force
  if (Test-Path "$app\recibido.log") { break }
  }
}
'== lo que ha recibido'; Get-Content "$app\recibido.log"
'== quitar'
Get-AppxPackage NexoDrop.Compartir | Remove-AppxPackage; "quedan $(@(Get-AppxPackage NexoDrop.Compartir).Count)"
