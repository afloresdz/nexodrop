; «Enviar a → NexoDrop» en el Explorador, que no pide permiso a nadie. El menú Compartir se enciende en los ajustes de la app.
!macro NSIS_HOOK_POSTINSTALL
  CreateShortcut "$SENDTO\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  ${If} $UpdateMode <> 1
    Delete "$SENDTO\${PRODUCTNAME}.lnk"
    ExecWait '"$INSTDIR\${MAINBINARYNAME}.exe" --salir-de-compartir'
  ${EndIf}
!macroend
