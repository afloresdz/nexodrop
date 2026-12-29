# Pulsa NexoDrop en el menú Compartir que esté abierto, como haría una persona. Dice qué aplicaciones salen en él.
param([string]$Nombre = 'NexoDrop', [int]$Segundos = 25)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$raiz = [Windows.Automation.AutomationElement]::RootElement
$buscado = New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::NameProperty), $Nombre
$fin = (Get-Date).AddSeconds($Segundos); $vistos = @{}
while ((Get-Date) -lt $fin) {
  foreach ($v in $raiz.FindAll('Children', [Windows.Automation.Condition]::TrueCondition)) {
    try {
      $quien = "$($v.Current.Name) [$($v.Current.ClassName), $((Get-Process -Id $v.Current.ProcessId).Name)]"
      if (!$vistos[$quien]) { $vistos[$quien] = 1; "ventana: $quien" }
      if ($v.Current.ClassName -in 'Shell_TrayWnd', 'Progman', 'ConsoleWindowClass', 'CabinetWClass') { continue }
      foreach ($e in $v.FindAll('Descendants', $buscado)) {
        $q = $e
        for ($i = 0; $i -lt 4 -and $q; $i++) {
          $p = $null
          if ($q.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$p)) { "pulsa $($q.Current.Name) [$($q.Current.ClassName)]"; $p.Invoke(); exit 0 }
          if ($q.TryGetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern, [ref]$p)) { "elige $($q.Current.Name) [$($q.Current.ClassName)]"; $p.Select(); $q.SetFocus(); Add-Type -AssemblyName System.Windows.Forms; [Windows.Forms.SendKeys]::SendWait('{ENTER}'); exit 0 }
          $q = [Windows.Automation.TreeWalker]::ControlViewWalker.GetParent($q)
        }
        "está, pero no se deja pulsar: $($e.Current.ClassName)"
      }
    } catch { }
  }
  Start-Sleep -Milliseconds 400
}
"MAL  $Nombre no sale en el menú"
foreach ($v in $raiz.FindAll('Children', [Windows.Automation.Condition]::TrueCondition)) {
  if ($v.Current.ClassName -in 'Shell_TrayWnd', 'Progman', 'ConsoleWindowClass') { continue }
  "== $($v.Current.Name) [$($v.Current.ClassName)]"
  ($v.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) | Select-Object -First 80 | ForEach-Object { "$($_.Current.ControlType.ProgrammaticName -replace 'ControlType.')=$($_.Current.Name)" }) -join ' | '
}
exit 1
