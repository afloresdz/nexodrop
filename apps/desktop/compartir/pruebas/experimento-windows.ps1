# EXPERIMENTO: ¿acepta Windows el paquete con un certificado que nace en la compilación, y dónde tiene que estar?
$ErrorActionPreference = 'Continue'
Set-Location "$PSScriptRoot\.."
(Get-ComputerInfo -Property OsName, OsBuildNumber, OsArchitecture | Format-List | Out-String).Trim()
"quién: $(whoami), sesión $((Get-Process -Id $PID).SessionId), interactiva $([Environment]::UserInteractive), administrador $(([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators'))"
$app = "$env:LOCALAPPDATA\NexoDrop"
New-Item -ItemType Directory -Force "$app\compartir" | Out-Null
Copy-Item pruebas\windows\target\debug\destino.exe "$app\nexo-desktop.exe"
Copy-Item ..\src-tauri\icons\128x128.png "$app\compartir\logo.png"
& .\windows\hacer.ps1 0.1.6 "$app\compartir"
Get-ChildItem -Recurse $app | ForEach-Object { "$($_.Length) $($_.FullName)" }
function Registrar($cuando) {
  "== registrar $cuando"
  try { Add-AppxPackage -Path "$app\compartir\NexoDrop.msix" -ExternalLocation $app -ErrorAction Stop } catch { ($_.Exception.Message -split "`n")[0..2] }
  $p = Get-AppxPackage NexoDrop.Compartir
  if ($p) { "bien: $($p.PackageFullName) en $($p.InstallLocation), $($p.SignatureKind), $($p.Status)" }
  [bool]$p | Out-Null
}
Registrar 'sin confianza'
Import-Certificate "$app\compartir\NexoDrop.cer" -CertStoreLocation Cert:\CurrentUser\TrustedPeople | Out-Null
Registrar 'con el certificado en Personas de confianza del usuario'
if (!(Get-AppxPackage NexoDrop.Compartir)) {
  Import-Certificate "$app\compartir\NexoDrop.cer" -CertStoreLocation Cert:\LocalMachine\TrustedPeople | Out-Null
  Registrar 'con el certificado en Personas de confianza del equipo'
}
if (!(Get-AppxPackage NexoDrop.Compartir)) { Get-AppxLog | Select-Object -First 20 | ForEach-Object Message; exit 1 }
$archivo = "$env:USERPROFILE\Documents\prueba compartir.txt"
'hola' | Set-Content $archivo
Add-Type -AssemblyName System.Windows.Forms, System.Drawing
function Foto($nombre) {
  $s = [Windows.Forms.SystemInformation]::VirtualScreen
  $b = New-Object Drawing.Bitmap $s.Width, $s.Height
  [Drawing.Graphics]::FromImage($b).CopyFromScreen($s.Location, [Drawing.Point]::Empty, $s.Size)
  $c = New-Object Drawing.Bitmap $b, ([int]($s.Width * .6)), ([int]($s.Height * .6))
  $m = New-Object IO.MemoryStream; $c.Save($m, [Drawing.Imaging.ImageFormat]::Jpeg)
  "FOTO $nombre $([Convert]::ToBase64String($m.ToArray()))"
}
foreach ($que in $archivo, 'https://example.com/a?b=c', 'Un texto suelto') {
  "-- $que"
  $o = Start-Process -PassThru pruebas\windows\target\debug\origen.exe "`"$que`"" -RedirectStandardOutput origen.log -RedirectStandardError origen.err
  Start-Sleep 5
  Foto "menu"
  powershell -NoProfile -File pruebas\elegir.ps1
  Start-Sleep 4
  Foto "despues"
  Get-Content origen.log, origen.err
  if (!$o.HasExited) { Stop-Process $o }
}
'== lo que ha recibido'; Get-Content "$app\recibido.log"
'== quitar'
Get-AppxPackage NexoDrop.Compartir | Remove-AppxPackage; "quedan $(@(Get-AppxPackage NexoDrop.Compartir).Count)"
