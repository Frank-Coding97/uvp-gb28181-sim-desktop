; productName 改名会改变 NSIS 卸载注册表键，升级前移除旧产品安装，保留 BUNDLEID 数据。
!define LEGACY_PRODUCT_NAME "UVP GB28181 Desktop"
!define LEGACY_UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${LEGACY_PRODUCT_NAME}"

Var LegacyInstallDir
Var LegacyDesktopShortcut
Var LegacyStartMenuShortcut

!macro NSIS_HOOK_PREINSTALL
  ReadRegStr $LegacyInstallDir SHCTX "Software\${MANUFACTURER}\${LEGACY_PRODUCT_NAME}" ""
  ${If} $LegacyInstallDir != ""
  ${AndIf} ${FileExists} "$LegacyInstallDir\uninstall.exe"
    ReadRegStr $R0 SHCTX "${LEGACY_UNINST_KEY}" "MainBinaryName"
    ${If} $R0 == "${MAINBINARYNAME}.exe"
      !insertmacro CheckIfAppIsRunning "${MAINBINARYNAME}.exe" "${PRODUCTNAME}"
      ; 先记录旧快捷方式，卸载成功且新安装完成后再替换。
      !insertmacro IsShortcutTarget "$DESKTOP\${LEGACY_PRODUCT_NAME}.lnk" "$LegacyInstallDir\${MAINBINARYNAME}.exe"
      Pop $LegacyDesktopShortcut
      !insertmacro IsShortcutTarget "$SMPROGRAMS\${LEGACY_PRODUCT_NAME}.lnk" "$LegacyInstallDir\${MAINBINARYNAME}.exe"
      Pop $LegacyStartMenuShortcut
      ; /UPDATE 使旧卸载器保留应用数据；_?= 等待原地卸载，不递归删除用户目录。
      ClearErrors
      ExecWait '"$LegacyInstallDir\uninstall.exe" /S /P /UPDATE _?=$LegacyInstallDir' $R0
      ${If} ${Errors}
      ${OrIf} $R0 != 0
      ${OrIf} ${FileExists} "$LegacyInstallDir\${MAINBINARYNAME}.exe"
        Abort "无法移除旧版安装，请关闭应用后重试。"
      ${EndIf}
      Delete "$LegacyInstallDir\uninstall.exe"
      RMDir "$LegacyInstallDir"
      ; 旧卸载器在 /UPDATE 模式下保留安装路径记录，待新安装成功后再清理。
    ${Else}
      StrCpy $LegacyInstallDir ""
    ${EndIf}
  ${Else}
    StrCpy $LegacyInstallDir ""
  ${EndIf}
  ; 旧卸载器可能使用相同路径，重新设置输出目录确保它存在。
  SetOutPath $INSTDIR
!macroend

!macro NSIS_HOOK_POSTINSTALL
  ${If} $LegacyInstallDir != ""
    ${If} $LegacyDesktopShortcut == 1
      Delete "$DESKTOP\${LEGACY_PRODUCT_NAME}.lnk"
      ${If} $NoShortcutMode != 1
        CreateShortcut "$DESKTOP\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
        !insertmacro SetLnkAppUserModelId "$DESKTOP\${PRODUCTNAME}.lnk"
      ${EndIf}
    ${EndIf}
    ${If} $LegacyStartMenuShortcut == 1
      Delete "$SMPROGRAMS\${LEGACY_PRODUCT_NAME}.lnk"
      ${If} $NoShortcutMode != 1
        CreateShortcut "$SMPROGRAMS\${PRODUCTNAME}.lnk" "$INSTDIR\${MAINBINARYNAME}.exe"
        !insertmacro SetLnkAppUserModelId "$SMPROGRAMS\${PRODUCTNAME}.lnk"
      ${EndIf}
    ${EndIf}
    DeleteRegKey SHCTX "Software\${MANUFACTURER}\${LEGACY_PRODUCT_NAME}"
  ${EndIf}
!macroend
