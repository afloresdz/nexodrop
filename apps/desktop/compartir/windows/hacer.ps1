# Hace el paquete con el que NexoDrop sale en el menú Compartir de Windows: lo usa `tauri.windows.conf.json`. Necesita PowerShell 7.
# Windows exige que vaya firmado por alguien de confianza en el equipo. La clave nace aquí, firma este único paquete y se destruye:
# el certificado que acompaña a la app no sirve para firmar nada más.
$ErrorActionPreference = 'Stop'
$app = "$PSScriptRoot\..\..\src-tauri"
$Version = (Get-Content -Raw "$app\tauri.conf.json" | ConvertFrom-Json).version
$Salida = "$app\compartir"
$arch = if ($env:PROCESSOR_ARCHITECTURE -eq 'ARM64') { 'arm64' } else { 'x64' }
$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\$arch\makeappx.exe" | Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1 -ExpandProperty DirectoryName
if (!$sdk) { throw 'Falta el SDK de Windows (makeappx).' }
function Usar($programa, [string[]]$datos) { & "$sdk\$programa.exe" @datos | Out-Host; if ($LASTEXITCODE) { throw "$programa ha terminado con $LASTEXITCODE" } }

$obra = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid())
New-Item -ItemType Directory -Force $obra, $Salida | Out-Null
$paquete = Join-Path $Salida 'NexoDrop.msix'
(Get-Content -Raw "$PSScriptRoot\AppxManifest.xml").Replace('Version="0.0.0.0"', "Version=`"$Version.0`"") | Set-Content -Encoding utf8 "$obra\AppxManifest.xml"
Usar makeappx @('pack', '/o', '/nv', '/d', $obra, '/p', $paquete)

$firma = New-SelfSignedCertificate -Type Custom -Subject 'CN=NexoDrop' -FriendlyName 'NexoDrop en el menú Compartir' -KeyUsage DigitalSignature -KeyExportPolicy NonExportable `
  -NotAfter (Get-Date).AddYears(20) -CertStoreLocation Cert:\CurrentUser\My -TextExtension @('2.5.29.37={text}1.3.6.1.5.5.7.3.3', '2.5.29.19={critical}{text}ca=0')
try {
  Usar signtool @('sign', '/fd', 'SHA256', '/sha1', $firma.Thumbprint, $paquete)
  Export-Certificate -Cert $firma -FilePath (Join-Path $Salida 'NexoDrop.cer') | Out-Null
} finally { Remove-Item -Path "Cert:\CurrentUser\My\$($firma.Thumbprint)" -DeleteKey }
Remove-Item -Recurse $obra
