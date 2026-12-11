; NSIS hooks for the Tauri installer (bundle.windows.nsis.installerHooks).
;
; Link runs in the tray all the time, so an update or uninstall would otherwise stop on Tauri's
; "Tacticus Planner Link is running! Click OK to kill it" prompt. Close it quietly first: the player
; asked to install or uninstall it. Link has no window, so taskkill needs /F.

!macro NSIS_HOOK_PREINSTALL
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "${MAINBINARYNAME}.exe"'
  Pop $0
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  nsExec::Exec '"$SYSDIR\taskkill.exe" /F /IM "${MAINBINARYNAME}.exe"'
  Pop $0
!macroend
