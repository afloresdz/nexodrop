# Pulsa lo que se llame así en cualquier ventana, como haría una persona. Vale «*» al final. Si no lo encuentra, dice lo que hay.
param([string]$Nombre = 'NexoDrop', [int]$Segundos = 25)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$raiz = [Windows.Automation.AutomationElement]::RootElement
$todo = [Windows.Automation.Condition]::TrueCondition
$buscado = if ($Nombre.EndsWith('*')) { $todo } else { New-Object Windows.Automation.PropertyCondition ([Windows.Automation.AutomationElement]::NameProperty), $Nombre }
$fin = (Get-Date).AddSeconds($Segundos); $vistos = @{}
while ((Get-Date) -lt $fin) {
  foreach ($v in $raiz.FindAll('Children', [Windows.Automation.Condition]::TrueCondition)) {
    try {
      $quien = "$($v.Current.Name) [$($v.Current.ClassName), $((Get-Process -Id $v.Current.ProcessId).Name)]"
      if (!$vistos[$quien]) { $vistos[$quien] = 1; "ventana: $quien" }
      if ($v.Current.ClassName -in 'Shell_TrayWnd', 'Progman', 'ConsoleWindowClass', 'CabinetWClass') { continue }
      foreach ($e in $v.FindAll('Descendants', $buscado)) {
        if ($e.Current.Name -notlike $Nombre) { continue }
        $q = $e
        for ($i = 0; $i -lt 4 -and $q; $i++) {
          $p = $null
          if ($q.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$p)) { "pulsa $($q.Current.Name) [$($q.Current.ClassName)]"; $p.Invoke(); exit 0 }
          if ($q.TryGetCurrentPattern([Windows.Automation.TogglePattern]::Pattern, [ref]$p)) { "cambia $($q.Current.Name)"; $p.Toggle(); exit 0 }
          if ($q.TryGetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern, [ref]$p)) { "elige $($q.Current.Name) [$($q.Current.ClassName)]"; $p.Select(); $q.SetFocus(); Add-Type -AssemblyName System.Windows.Forms; [Windows.Forms.SendKeys]::SendWait('{ENTER}'); exit 0 }
          $q = [Windows.Automation.TreeWalker]::ControlViewWalker.GetParent($q)
        }
        "está, pero no se deja pulsar: $($e.Current.ClassName)"
      }
    } catch { }
  }
  Start-Sleep -Milliseconds 400
}
"MAL  $Nombre no está"
foreach ($v in $raiz.FindAll('Children', [Windows.Automation.Condition]::TrueCondition)) {
  if ($v.Current.ClassName -in 'Shell_TrayWnd', 'Progman', 'ConsoleWindowClass') { continue }
  "== $($v.Current.Name) [$($v.Current.ClassName)]"
  ($v.FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition) | Select-Object -First 80 | ForEach-Object { "$($_.Current.ControlType.ProgrammaticName -replace 'ControlType.')=$($_.Current.Name)" }) -join ' | '
}
exit 1
