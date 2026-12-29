# Instala NexoDrop, lo pone en el menú Compartir desde sus ajustes y comparte con él desde otra app, como haría una persona:
# probar-windows.ps1 <instalador.exe>. Es para las máquinas de GitHub: cambia un ajuste de seguridad y deja la app desinstalada.
param([Parameter(Mandatory)][string]$Instalador)
$ErrorActionPreference = 'Continue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$Instalador = (Resolve-Path $Instalador).Path
Set-Location $PSScriptRoot
$script:mal = 0
$app = "$env:LOCALAPPDATA\NexoDrop"; $exe = "$app\nexo-desktop.exe"; $enviar = "$env:APPDATA\Microsoft\Windows\SendTo\NexoDrop.lnk"
$ventana = 'Compartir con NexoDrop'
Add-Type -AssemblyName System.Windows.Forms, System.Drawing, UIAutomationClient, UIAutomationTypes
Add-Type -Namespace Raton -Name Api -MemberDefinition '[DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y); [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, IntPtr e); [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow(); [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowText(IntPtr w, System.Text.StringBuilder s, int n);'
# Cierra el menú Inicio, que a veces sale solo.
function Escape { [Windows.Forms.SendKeys]::SendWait('{ESC}'); Start-Sleep -Milliseconds 600 }
function Bien($que, [bool]$si) { if ($si) { "bien  $que" } else { "MAL   $que"; $script:mal = 1 } }
function Esperar($segundos, $que) { for ($i = 0; $i -lt $segundos * 2; $i++) { if (& $que) { return $true }; Start-Sleep -Milliseconds 500 }; $false }
function Pulsar($x, $y) { [Raton.Api]::SetCursorPos($x, $y) | Out-Null; Start-Sleep -Milliseconds 200; [Raton.Api]::mouse_event(2, 0, 0, 0, [IntPtr]::Zero); Start-Sleep -Milliseconds 80; [Raton.Api]::mouse_event(4, 0, 0, 0, [IntPtr]::Zero) }
function Foto($nombre) {
  $s = [Windows.Forms.SystemInformation]::VirtualScreen
  $b = New-Object Drawing.Bitmap $s.Width, $s.Height
  [Drawing.Graphics]::FromImage($b).CopyFromScreen($s.Location, [Drawing.Point]::Empty, $s.Size)
  $m = New-Object IO.MemoryStream; $b.Save($m, [Drawing.Imaging.ImageFormat]::Jpeg)
  "FOTO $($nombre -replace ' ', '-') $([Convert]::ToBase64String($m.ToArray()))"
}
function Ventanas { [Windows.Automation.AutomationElement]::RootElement.FindAll('Children', [Windows.Automation.Condition]::TrueCondition) }
function Abierta($titulo) { Ventanas | Where-Object { $_.Current.Name -eq $titulo } | Select-Object -First 1 }
function Letras($w) { ($w.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) | ForEach-Object { $_.Current.Name } | Where-Object { $_ } | Select-Object -Unique) -join ' | ' }
function Cerrar($titulo) { $w = Abierta $titulo; if ($w) { $w.GetCurrentPattern([Windows.Automation.WindowPattern]::Pattern).Close() } }
function Paquete { Get-AppxPackage NexoDrop.Compartir }
function Elegir($nombre, $segundos = 12) { powershell -NoProfile -File elegir.ps1 -Nombre $nombre -Segundos $segundos | ForEach-Object { '      ' + $_.Substring(0, [Math]::Min(500, $_.Length)) } }
# La app va sin permiso de administrador, como en casa: si no, Windows no dejaría que lo compartido llegara hasta ella.
function Arrancar([string]$datos) {
  $hacer = if ($datos) { New-ScheduledTaskAction -Execute $exe -Argument $datos } else { New-ScheduledTaskAction -Execute $exe }
  Register-ScheduledTask -Force -TaskName NexoDrop -Action $hacer -Principal (New-ScheduledTaskPrincipal -UserId "$env:USERDOMAIN\$env:USERNAME" -LogonType Interactive -RunLevel Limited) | Start-ScheduledTask
}
(Get-ComputerInfo -Property OsName, OsBuildNumber, OsArchitecture | Format-List | Out-String).Trim()
# Nadie puede contestar aquí a la pregunta del administrador: se da por contestada que sí.
Set-ItemProperty HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\System ConsentPromptBehaviorAdmin 0
# El asistente de bienvenida tapa la pantalla.
Get-Process | Where-Object { $_.ProcessName -in 'WWAHost', 'CloudExperienceHostBroker', 'SystemPropertiesPerformance', 'UserOOBEBroker', 'WebExperienceHostApp', 'msedgewebview2' -or $_.MainWindowTitle -eq 'Microsoft account' } | Stop-Process -Force

Escape
(New-Object -ComObject Shell.Application).MinimizeAll()
Start-Process $Instalador /S -Wait
Bien 'instalada' (Test-Path $exe)
Bien '«Enviar a» del Explorador' (Test-Path $enviar)
# Lo que la persona contesta la primera vez al cortafuegos. Sin contestar, su aviso tapa todo lo demás.
New-NetFirewallRule -DisplayName NexoDrop -Direction Inbound -Program $exe -Action Allow | Out-Null
Get-ChildItem "$app\compartir" | ForEach-Object { "      $($_.Name) $($_.Length)" }
Arrancar
Bien 'la app sale al abrirla' (Esperar 40 { Abierta 'NexoDrop' })
Start-Sleep 4
Elegir 'Ajustes de este equipo'
Start-Sleep 2; Foto 'ajustes'
Elegir 'En el menú Compartir de Windows*'
Bien 'el interruptor la pone en el menú Compartir' (Esperar 70 { Paquete })
Bien 'el certificado no se queda en el equipo' (Esperar 15 { !(Get-ChildItem Cert:\LocalMachine\TrustedPeople | Where-Object Subject -eq 'CN=NexoDrop') })
Paquete | Format-List PackageFullName, Status | Out-String | ForEach-Object { $_.Trim() }
Start-Sleep 2; Foto 'encendido'
Cerrar 'NexoDrop'

function Llega($que, $busca) {
  Bien "$que" (Esperar 25 { Abierta $ventana })
  Start-Sleep 3; Foto $que
  $w = Abierta $ventana
  if ($w) { $dice = Letras $w; "      dice: $dice"; Bien "$que`: enseña lo compartido" ($dice -like "*$busca*") }
  $s = New-Object Text.StringBuilder 200; [Raton.Api]::GetWindowText([Raton.Api]::GetForegroundWindow(), $s, 200) | Out-Null; "      delante: $s"
}
function Compartir($que, $cosa, $busca) {
  # El menú de Windows no siempre sale a la primera en estas máquinas.
  foreach ($vez in 1..3) {
    Start-Process -NoNewWindow windows\target\debug\origen.exe "`"$cosa`"" -RedirectStandardOutput origen.log
    if (!(Esperar 10 { Abierta 'Origen' })) { 'MAL   la app que comparte no ha salido'; continue }
    Start-Sleep 1; Pulsar 60 200; Start-Sleep 4
    if ($vez -eq 1) { Foto "menu $que" }
    $r = Elegir 'NexoDrop'; $r | Select-Object -First 8
    Start-Sleep 1; Get-Process origen -ErrorAction SilentlyContinue | Stop-Process -Force
    Get-Content origen.log | ForEach-Object { "      origen: $_" }
    if ($r -match 'pulsa') { break }
  }
  Llega $que $busca
  Cerrar $ventana; Start-Sleep 1
}
$archivo = "$env:USERPROFILE\Documents\prueba compartir.txt"; 'hola' | Set-Content $archivo
$otro = "$env:USERPROFILE\Documents\otra.txt"; 'hola' | Set-Content $otro
Compartir 'un archivo con la app abierta' $archivo 'prueba compartir.txt'
Compartir 'un enlace con la app abierta' 'https://example.com/a' 'https://example.com/a'
Get-Process nexo-desktop | Stop-Process -Force; Start-Sleep 2
Compartir 'un texto con la app cerrada' 'Un texto suelto' 'Un texto suelto'
Bien 'y sin abrir la ventana de siempre' (!(Abierta 'NexoDrop'))
Bien 'queda una sola app en marcha' (@(Get-Process nexo-desktop -ErrorAction SilentlyContinue).Count -eq 1)
Arrancar "`"$archivo`" `"$otro`""
Llega 'dos archivos con «Enviar a»' '2 archivos'
Cerrar $ventana

Get-Process nexo-desktop | Stop-Process -Force; Start-Sleep 1
Start-Process "$app\uninstall.exe" /S -Wait
Bien 'al desinstalarla sale del menú Compartir' (Esperar 30 { !(Paquete) })
Bien 'y de «Enviar a»' (!(Test-Path $enviar))
exit $script:mal
