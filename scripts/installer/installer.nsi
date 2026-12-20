; Bộ cài Lịch Âm Dương (bản native). Cài theo người dùng, đè lên bản 1.3.0 mà vẫn giữ dữ liệu và mục tự khởi động.
; Build: node scripts/build-installer.mjs (cần makensis). Các -D: VERSION, EXE (đường dẫn file chạy mới), ROOT (gốc repo),
; tùy chọn PRODUCT/EXENAME để thử mà không đụng bản đang cài thật.
Unicode true
!ifndef PRODUCT
  !define PRODUCT "LichAmDuong"
!endif
!ifndef EXENAME
  !define EXENAME "lunar-widget.exe"
!endif
!define AUMID "vn.lunarwidget.desktop"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT}"
!define RUNKEY "Software\Microsoft\Windows\CurrentVersion\Run"

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "FileFunc.nsh"

Name "Lịch Âm Dương"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${PRODUCT}"
InstallDirRegKey HKCU "Software\${PRODUCT}" ""
RequestExecutionLevel user
BrandingText "Anh Tiên Sinh"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Lịch Âm Dương"
VIAddVersionKey "CompanyName" "Anh Tiên Sinh"
VIAddVersionKey "FileDescription" "Widget lịch âm dương cho Windows"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "© 2026 Anh Tiên Sinh"

!define MUI_ICON "${ROOT}\crates\app\assets\icon.ico"
!define MUI_UNICON "${ROOT}\crates\app\assets\icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${EXENAME}"
!define MUI_FINISHPAGE_RUN_TEXT "Mở Lịch Âm Dương"
!insertmacro MUI_PAGE_LICENSE "${ROOT}\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Vietnamese"

Var Existing

; Cài lại: đã có bản cài thì hỏi nâng cấp/cài lại hay gỡ. Chạy im lặng (/S) thì luôn nâng cấp.
Function .onInit
  ReadRegStr $Existing HKCU "${UNKEY}" "UninstallString"
  ${If} $Existing != ""
  ${AndIfNot} ${Silent}
    MessageBox MB_YESNOCANCEL|MB_ICONQUESTION "Lịch Âm Dương đã được cài.$\r$\n$\r$\nCó: cài lại hoặc nâng cấp (giữ dữ liệu của bạn)$\r$\nKhông: gỡ cài đặt$\r$\nHủy: thoát" IDYES upgrade IDNO remove
    Abort
  remove:
    ExecWait '$Existing _?=$INSTDIR'
    Abort
  upgrade:
  ${EndIf}
FunctionEnd

Section "Install"
  ; Đóng bản đang chạy (cả tên cũ lẫn mới) để ghi đè được file.
  nsExec::Exec 'taskkill /F /IM "${EXENAME}"'
  Sleep 600
  SetOutPath "$INSTDIR"
  ; Dọn file chạy của bản trước nếu tên khác; dữ liệu nằm ở %APPDATA%, không đụng tới.
  File "/oname=${EXENAME}" "${EXE}"
  File "/oname=LICENSE.txt" "${ROOT}\LICENSE"
  File "${ROOT}\PRIVACY.md"
  File "${ROOT}\THIRD-PARTY-NOTICES.txt"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  CreateShortcut "$SMPROGRAMS\${PRODUCT}.lnk" "$INSTDIR\${EXENAME}" "" "$INSTDIR\${EXENAME}" 0
  InitPluginsDir
  File "/oname=$PLUGINSDIR\set-aumid.ps1" "${ROOT}\scripts\installer\set-aumid.ps1"
  nsExec::ExecToLog 'powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File "$PLUGINSDIR\set-aumid.ps1" -Shortcut "$SMPROGRAMS\${PRODUCT}.lnk" -AppId "${AUMID}"'

  ; Đã bật tự khởi động thì trỏ lại đúng file chạy mới.
  ClearErrors
  ReadRegStr $0 HKCU "${RUNKEY}" "${PRODUCT}"
  ${If} $0 != ""
    WriteRegStr HKCU "${RUNKEY}" "${PRODUCT}" '"$INSTDIR\${EXENAME}"'
  ${EndIf}

  WriteRegStr HKCU "Software\${PRODUCT}" "" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "${PRODUCT}"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNKEY}" "Publisher" "Anh Tiên Sinh"
  WriteRegStr HKCU "${UNKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\${EXENAME}"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\uninstall.exe"'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1

  ; Cài im lặng (/S) không có trang cuối: tự mở app để biểu tượng khay hiện ngay.
  ${If} ${Silent}
    Exec '"$INSTDIR\${EXENAME}"'
  ${EndIf}
SectionEnd

Section "Uninstall"
  nsExec::Exec 'taskkill /F /IM "${EXENAME}"'
  Sleep 600
  Delete "$INSTDIR\${EXENAME}"
  Delete "$INSTDIR\LICENSE.txt"
  Delete "$INSTDIR\PRIVACY.md"
  Delete "$INSTDIR\THIRD-PARTY-NOTICES.txt"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${PRODUCT}.lnk"
  DeleteRegValue HKCU "${RUNKEY}" "${PRODUCT}"
  DeleteRegKey HKCU "${UNKEY}"
  DeleteRegKey HKCU "Software\${PRODUCT}"
  ; Dữ liệu người dùng (%APPDATA%) để nguyên.
SectionEnd
