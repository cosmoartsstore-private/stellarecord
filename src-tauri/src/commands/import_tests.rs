#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diff_import_completion_reports_partial_success() {
        let summary = analyze::DiffImportSummary {
            total_count: 3,
            failed_filenames: vec!["output_log_failed.txt".to_string()],
        };

        assert_eq!(
            format_diff_import_completion(&summary),
            (
                "2 件完了、1 件失敗（成功分は保存済み）: output_log_failed.txt".to_string(),
                "2/3".to_string(),
            )
        );
    }

    #[test]
    fn diff_import_completion_reports_full_success() {
        let summary = analyze::DiffImportSummary {
            total_count: 3,
            failed_filenames: Vec::new(),
        };

        assert_eq!(
            format_diff_import_completion(&summary),
            (
                "ログの取り込みが完了しました。".to_string(),
                "100%".to_string(),
            )
        );
    }

    #[test]
    fn diff_import_completion_truncates_failed_filenames_only_above_five() {
        let five_failed = analyze::DiffImportSummary {
            total_count: 6,
            failed_filenames: (1..=5).map(|i| format!("log_{i}.txt")).collect(),
        };
        let (msg5, frac5) = format_diff_import_completion(&five_failed);
        assert_eq!(frac5, "1/6");
        assert!(msg5.contains("log_5.txt"));
        assert!(!msg5.contains("ほか"));

        let six_failed = analyze::DiffImportSummary {
            total_count: 6,
            failed_filenames: (1..=6).map(|i| format!("log_{i}.txt")).collect(),
        };
        let (msg6, frac6) = format_diff_import_completion(&six_failed);
        assert_eq!(frac6, "0/6");
        assert!(msg6.contains("log_5.txt"));
        assert!(!msg6.contains("log_6.txt"));
        assert!(msg6.contains("ほか1件"));
    }
}
