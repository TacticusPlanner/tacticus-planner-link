; NSIS hooks for the Tauri installer (bundle.windows.nsis.installerHooks).
;
; The Finish page drops Tauri's "Create desktop shortcut" box: Link lives in the tray, and opening it
; again does nothing visible. The Start menu shortcut stays, so Windows search still finds it.

!macro NSIS_HOOK_PREFINISHPAGE
  !undef MUI_FINISHPAGE_SHOWREADME
  !undef MUI_FINISHPAGE_SHOWREADME_TEXT
  !undef MUI_FINISHPAGE_SHOWREADME_FUNCTION
!macroend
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
