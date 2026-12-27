; Orbyte's installer. Made by "build.bat installer" with NSIS (https://nsis.sourceforge.io).
; It installs for the current user only, so it needs no administrator rights and Orbyte can update itself.
Unicode true
!ifndef VERSION | SRC | OUT
  !error "Run build.bat installer instead"
!endif
!include MUI2.nsh
!include x64.nsh
!include WinVer.nsh
!include LogicLib.nsh
!include FileFunc.nsh

Name "Orbyte"
OutFile "${OUT}"
RequestExecutionLevel user
InstallDir "$LOCALAPPDATA\Programs\Orbyte"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbyte"
InstallDirRegKey HKCU "${KEY}" "InstallLocation"
SetCompressor /SOLID lzma
ManifestDPIAware true
ManifestSupportedOS all
BrandingText "Orbyte ${VERSION}"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Orbyte"
VIAddVersionKey "FileDescription" "Orbyte setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "ProductVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Orbyte contributors"

!define ICO "..\app\orbyte.ico" ; NSIS works from this folder
!define MUI_ICON "${ICO}"
!define MUI_UNICON "${ICO}"
!define MUI_ABORTWARNING
!define MUI_COMPONENTSPAGE_NODESC
!define MUI_FINISHPAGE_RUN "$INSTDIR\orbyte.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Open Orbyte"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

; An open program can't be written to. Ask, rather than closing someone's stream.
!macro WaitUntilClosed un
Function ${un}WaitUntilClosed
  again:
  ${IfNot} ${FileExists} "$INSTDIR\orbyte.exe"
    Return
  ${EndIf}
  ClearErrors
  FileOpen $0 "$INSTDIR\orbyte.exe" a
  ${IfNot} ${Errors}
    FileClose $0
    Return
  ${EndIf}
  MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "Orbyte is open. Close it, then press Retry." /SD IDCANCEL IDRETRY again
  Abort
FunctionEnd
!macroend
!insertmacro WaitUntilClosed ""
!insertmacro WaitUntilClosed "un."

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Orbyte needs 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
  ${IfNot} ${AtLeastBuild} 18362
    MessageBox MB_ICONSTOP "Orbyte needs Windows 10 version 1903 or later." /SD IDOK
    Abort
  ${EndIf}
FunctionEnd

Section "Orbyte" Main
  SectionIn RO
  Call WaitUntilClosed
  SetOutPath "$INSTDIR"
  SetOverwrite on
  File "${SRC}\orbyte.exe"
  File "${SRC}\orbyte-camera.dll"
  File /nonfatal "${SRC}\WebView2Loader.dll"
  File "${SRC}\README.txt"
  File "${SRC}\LICENSE"
  File "${SRC}\FDK-AAC-NOTICE.txt"
  SetOutPath "$INSTDIR\docs"
  File "${SRC}\docs\*.md"
  SetOutPath "$INSTDIR"
  CreateShortCut "$SMPROGRAMS\Orbyte.lnk" "$INSTDIR\orbyte.exe"

  WriteUninstaller "$INSTDIR\uninstall.exe"
  WriteRegStr HKCU "${KEY}" "DisplayName" "Orbyte"
  WriteRegStr HKCU "${KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${KEY}" "DisplayIcon" "$INSTDIR\orbyte.exe"
  WriteRegStr HKCU "${KEY}" "Publisher" "Orbyte"
  WriteRegStr HKCU "${KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${KEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKCU "${KEY}" "QuietUninstallString" '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKCU "${KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${KEY}" "NoRepair" 1
  ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
  WriteRegDWORD HKCU "${KEY}" "EstimatedSize" $0

  ; The interface runs in WebView2. Windows 11 has it, and so do most Windows 10 PCs.
  !define EDGE "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
  ReadRegStr $0 HKLM "SOFTWARE\${EDGE}" "pv"
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    ReadRegStr $0 HKCU "Software\${EDGE}" "pv"
  ${EndIf}
  ${If} $0 == ""
  ${OrIf} $0 == "0.0.0.0"
    MessageBox MB_YESNO|MB_ICONQUESTION "Orbyte needs Microsoft Edge WebView2, which isn't on this PC.$\r$\n$\r$\nDownload it from Microsoft and install it now?" /SD IDNO IDNO skip
    DetailPrint "Getting WebView2 from Microsoft"
    InitPluginsDir
    ; Only run what Microsoft signed.
    nsExec::ExecToLog `powershell -NoProfile -ExecutionPolicy Bypass -Command "$$ErrorActionPreference='Stop'; [Net.ServicePointManager]::SecurityProtocol='Tls12'; $$f='$PLUGINSDIR\webview2.exe'; Invoke-WebRequest -UseBasicParsing 'https://go.microsoft.com/fwlink/p/?LinkId=2124703' -OutFile $$f; $$s=Get-AuthenticodeSignature $$f; if($$s.Status -ne 'Valid' -or $$s.SignerCertificate.Subject -notmatch 'O=Microsoft Corporation'){exit 1}; exit (Start-Process $$f '/silent /install' -Wait -PassThru).ExitCode"`
    Pop $0
    ${If} $0 != "0"
      MessageBox MB_ICONEXCLAMATION "WebView2 didn't install. Get it from Microsoft's website before you open Orbyte." /SD IDOK
    ${EndIf}
    skip:
  ${EndIf}
SectionEnd

Section "Desktop shortcut" Desk
  CreateShortCut "$DESKTOP\Orbyte.lnk" "$INSTDIR\orbyte.exe"
SectionEnd

Section "Uninstall"
  Call un.WaitUntilClosed
  ; The virtual camera is shared by the whole PC, so Windows asks before it's removed.
  ${If} ${FileExists} "$PROGRAMFILES64\Orbyte\orbyte-camera.dll"
    MessageBox MB_YESNO|MB_ICONQUESTION "Remove Orbyte's virtual camera too?" /SD IDNO IDNO keep
    ExecShellWait "runas" "$INSTDIR\orbyte.exe" "--camera-remove" SW_HIDE
    keep:
  ${EndIf}
  ; Only files this installer or an update put here, in case the folder holds something else.
  Delete "$INSTDIR\orbyte.exe"
  Delete "$INSTDIR\orbyte.old.exe"
  Delete "$INSTDIR\orbyte-camera.dll"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\FDK-AAC-NOTICE.txt"
  Delete "$INSTDIR\docs\PLUGINS.md"
  Delete "$INSTDIR\docs\THEMES.md"
  RMDir "$INSTDIR\docs"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Orbyte.lnk"
  Delete "$DESKTOP\Orbyte.lnk"
  DeleteRegKey HKCU "${KEY}"
  MessageBox MB_ICONINFORMATION "Orbyte is removed. Your scenes, settings and recordings are still on this PC, in case you come back." /SD IDOK
SectionEnd
