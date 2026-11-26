#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn ensure_parent_dir_creates_missing_parent() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir
            .path()
            .join("nested")
            .join("sub")
            .join("stellarecord.db");
        assert!(!db_path.parent().unwrap().exists());

        ensure_parent_dir(&db_path).unwrap();
        assert!(db_path.parent().unwrap().exists());
    }

    #[test]
    fn ensure_parent_dir_noop_when_parent_exists() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("stellarecord.db");
        // 親（tempdir 自体）は既に存在する
        ensure_parent_dir(&db_path).unwrap();
        assert!(dir.path().exists());
    }

    #[test]
    fn ensure_parent_dir_ok_for_rootless_path() {
        // 親を持たない相対パスでもエラーにならない
        ensure_parent_dir(std::path::Path::new("file.db")).unwrap();
    }

    #[test]
    fn installer_script_preserves_archives_and_cleans_app_state_only_on_normal_uninstall() {
        let script = include_str!("../../windows/installer.nsi");

        // 再導入・更新時は既存uninstallerへ必ず /UPDATE を渡し、DB・設定の誤削除を防ぐ。
        let reinst_block = script
            .split("reinst_uninstall:")
            .nth(1)
            .and_then(|rest| rest.split("reinst_done:").next())
            .unwrap();
        assert!(reinst_block.contains("StrCpy $R1 \"$R1 /UPDATE\""));
        assert!(!reinst_block.contains("${IfThen} $UpdateMode = 1 ${|} StrCpy $R1 \"$R1 /UPDATE\""));

        // インストール時は通常実行だけ過去の取込許可をクリアし、/UPDATE では保持する。
        let install_section = script
            .split("Section Install")
            .nth(1)
            .and_then(|rest| rest.split("SectionEnd").next())
            .unwrap();
        assert!(install_section.contains("${If} $UpdateMode <> 1"));
        assert!(install_section.contains("!insertmacro ClearStartupImportConsent"));

        // アンインストール時は Data\archive や Polaris 設定を決して再帰削除・削除しない。
        let uninstall_section = script
            .split("Section Uninstall")
            .nth(1)
            .and_then(|rest| rest.split("SectionEnd").next())
            .unwrap();
        assert!(!uninstall_section.contains("RmDir /r \"$INSTDIR\\Data\\archive\""));
        assert!(!uninstall_section.contains("RmDir /r \"$INSTDIR\\Data\""));
        assert!(!uninstall_section.contains("Polaris"));

        // アプリ固有データと StellaRecord 設定の削除は $UpdateMode <> 1 ガード配下に存在する。
        for expected in [
            "RmDir /r \"$INSTDIR\\Data\\db\"",
            "RmDir /r \"$INSTDIR\\Data\\logs\"",
            "RmDir /r \"$INSTDIR\\Data\\EBWebView\"",
            "RmDir /r \"$APPDATA\\${BUNDLEID}\"",
            "RmDir /r \"$LOCALAPPDATA\\${BUNDLEID}\"",
            "DeleteRegValue HKCU \"Software\\Microsoft\\Windows\\CurrentVersion\\Run\" \"${PRODUCTNAME}\"",
            "DeleteRegKey HKCU \"Software\\CosmoArtsStore\\StellaRecord\"",
            "RmDir \"$INSTDIR\\Data\"",
        ] {
            assert!(uninstall_section.contains(expected), "Section Uninstall に必須手順がありません: {expected}");
        }

        // 確認画面の文言は /UPDATE と通常アンインストールで実態に一致させる。
        assert!(script.contains("MUI_UNCONFIRMPAGE_TEXT_TOP \"$UnconfirmTextTop\""));
        assert!(script.contains("圧縮ログ（アーカイブ）は残ります。"));
        assert!(script.contains("圧縮ログ、DB、設定は残ります。"));
    }

    include!("native_command_tests.rs");
    include!("native_cross_app_tests.rs");
    include!("native_single_instance_tests.rs");
    include!("native_sibling_registry_tests.rs");
    include!("native_headless_outcome_tests.rs");
    include!("native_ipc_tests.rs");
    include!("native_startup_tests.rs");
}
