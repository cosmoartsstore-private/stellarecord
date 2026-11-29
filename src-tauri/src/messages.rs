//! Rust 側の表示文言とエラー詳細の型付き定義。

pub mod analyze {
    use std::fmt::Display;

    pub fn db_init_main_db_restore_failed(error: &dyn Display, rollback_error: &dyn Display) -> String {
        format!("DBを初期化できませんでした: {error}; 初期化前の状態への復元にも失敗しました: {rollback_error}")
    }
    pub fn db_validate_current_schema_incompatible(table: &dyn Display) -> String {
        format!("対応していないDB形式です（{table}）。既存DBは自動更新しません。")
    }
    pub const CONSTANTS_ROLLBACK_CANCELLED: &str = "解析を中断しました。変更はロールバックされました。";
    pub fn rollback_outer_transaction_database_rollback_failed(context: &dyn Display) -> String {
        format!("{context}: メイン DB をロールバックできませんでした")
    }
    pub fn rollback_savepoint_database_savepoint_rollback_failed(context: &dyn Display) -> String {
        format!("{context}: メイン DB savepoint をロールバックできませんでした")
    }
    pub fn collect_log_files_directory_read_failed(arg1: &dyn Display, arg2: &dyn Display) -> String {
        format!("Data ディレクトリを読み取れませんでした [{arg1}]: {arg2}")
    }
    pub fn collect_log_files_entry_read_failed(err: &dyn Display) -> String {
        format!("Data エントリを読み取れませんでした: {err}")
    }
    pub const WITH_LOG_CONTENT_READER_LOG_OPEN_FAILED: &str = "圧縮ログを開けませんでした";
    pub const WITH_LOG_CONTENT_READER_LOG_ZSTD_FAILED: &str = "圧縮ログの zstd デコーダーを初期化できませんでした";
    pub const WITH_LOG_CONTENT_READER_LOG_ENTRY_ENTRY_LIST_READ_FAILED: &str = "圧縮ログのエントリ一覧を取得できませんでした";
    pub const WITH_LOG_CONTENT_READER_LOG_MISSING: &str = "圧縮ログに解析対象がありませんでした";
    pub const WITH_LOG_CONTENT_READER_LOG_INCOMPLETE: &str = "アーカイブ内のログ本文が宣言サイズより短いため、取り込みを中止しました";
    pub const WITH_LOG_CONTENT_READER_LOG_ENTRY_READ_FAILED: &str = "圧縮ログのエントリを読めませんでした";
    pub const WITH_LOG_CONTENT_READER_LOG_FILE_OPEN_FAILED: &str = "ログファイルを開けませんでした";
    pub const FINGERPRINT_LOG_CONTENT_LOG_READ_FAILED: &str = "ログ本文を読み取れませんでした";
    pub const FINGERPRINT_LOG_CONTENT_LOG_LIMIT_EXCEEDED: &str = "ログ本文のサイズが上限を超えました";
    pub fn run_diff_import_database_open_failed(arg1: &dyn Display) -> String {
        format!("メイン DB を開けませんでした [{arg1}]")
    }
    pub const RUN_DIFF_IMPORT_DATABASE_FAILED: &str = "メイン DB を初期化できませんでした";
    pub const RUN_DIFF_IMPORT_LOG_TEXT: &str = "取り込むログはありません";
    pub fn run_diff_import_log_count(arg1: &dyn Display) -> String {
        format!("{arg1} 件のログを取り込みます")
    }
    pub const RUN_DIFF_IMPORT_DATABASE_TRANSACTION_BEGIN_FAILED: &str = "メイン DB トランザクションを開始できませんでした";
    pub const RUN_DIFF_IMPORT_CANCELLED: &str = "解析中断時";
    pub fn run_diff_import_text(filename: &dyn Display) -> String {
        format!("取り込み中: {filename}")
    }
    pub const RUN_DIFF_IMPORT_DATABASE_SAVEPOINT_BEGIN_FAILED: &str = "メイン DB savepoint を開始できませんでした";
    pub const RUN_DIFF_IMPORT_DATABASE_SAVEPOINT_COMMIT_FAILED: &str = "メイン DB savepoint を確定できませんでした";
    pub fn run_diff_import_unchanged_log_skipped(filename: &dyn Display) -> String {
        format!("取り込み済み（変更なし）: {filename}")
    }
    pub fn run_diff_import_completed(filename: &dyn Display) -> String {
        format!("取り込み完了: {filename}")
    }
    pub const RUN_DIFF_IMPORT_FILE_ROLLBACK_TEXT: &str = "ファイル単位ロールバック時";
    pub fn run_diff_import_log_import_error(filename: &dyn Display, err: &dyn Display) -> String {
        format!("[StellaRecord] エラー ({filename}): {err}")
    }
    pub const RUN_DIFF_IMPORT_DATABASE_COMMIT_FAILED: &str = "メイン DB 反映を確定できませんでした";
    pub fn run_diff_import_save_failed(failed_count: &dyn Display) -> String {
        format!("{failed_count} 件のログを取り込めませんでした（成功分は保存済み）")
    }
    pub const RUN_DIFF_IMPORT_PROCESSING_COMPLETED: &str = "ログの取り込みが完了しました";
    pub const PARSE_AND_IMPORT_READER_STARTED: &str = "ログを解析しています…";
    pub const PARSE_AND_IMPORT_READER_LOG_READ_FAILED: &str = "ログ行を読み取れませんでした";
    pub fn parse_and_import_reader_text(line_count: &dyn Display) -> String {
        format!("{line_count} 行を解析中…")
    }
    pub fn parse_and_import_reader_timestamp_text(filename: &dyn Display, ts_str: &dyn Display) -> String {
        format!("タイムスタンプのパースをスキップしました [{filename}]: {ts_str}")
    }
    pub fn parse_and_import_reader_invalid_utf8_replaced(filename: &dyn Display, invalid_utf8_line_count: &dyn Display) -> String {
        format!("無効な UTF-8 を含むログ行を置換して取り込みました [{filename}]: {invalid_utf8_line_count} 行")
    }
    pub const PARSE_AND_IMPORT_READER_COMMITTING: &str = "解析結果を保存しています…";
    pub fn run_enhanced_import_batch_database_open_failed(arg1: &dyn Display) -> String {
        format!("メイン DB を開けませんでした [{arg1}]")
    }
    pub const RUN_ENHANCED_IMPORT_BATCH_DATABASE_FAILED: &str = "メイン DB を初期化できませんでした";
    pub const RUN_ENHANCED_IMPORT_BATCH_LOG_TEXT: &str = "取り込むログはありません";
    pub const RUN_ENHANCED_IMPORT_BATCH_DATABASE_TRANSACTION_BEGIN_FAILED: &str = "メイン DB トランザクションを開始できませんでした";
    pub const RUN_ENHANCED_IMPORT_BATCH_CANCELLED: &str = "解析中断時";
    pub const RUN_ENHANCED_IMPORT_BATCH_FILE_FAILED: &str = "対象ファイル名を解決できませんでした";
    pub fn run_enhanced_import_batch_text(filename: &dyn Display) -> String {
        format!("取り込み中: {filename}")
    }
    pub const RUN_ENHANCED_IMPORT_BATCH_DATABASE_SAVEPOINT_BEGIN_FAILED: &str = "メイン DB savepoint を開始できませんでした";
    pub const RUN_ENHANCED_IMPORT_BATCH_DATABASE_SAVEPOINT_COMMIT_FAILED: &str = "メイン DB savepoint を確定できませんでした";
    pub fn run_enhanced_import_batch_unchanged_log_skipped(filename: &dyn Display) -> String {
        format!("取り込み済み（変更なし）: {filename}")
    }
    pub fn run_enhanced_import_batch_completed(filename: &dyn Display) -> String {
        format!("取り込み完了: {filename}")
    }
    pub const RUN_ENHANCED_IMPORT_BATCH_LOG_ROLLBACK_TEXT: &str = "対象ログロールバック時";
    pub const RUN_ENHANCED_IMPORT_BATCH_PARSE_ERROR_CONTEXT: &str = "解析エラー時";
    pub const RUN_ENHANCED_IMPORT_BATCH_LOG_IMPORT_FAILED: &str = "対象ログを取り込めませんでした";
    pub const RUN_ENHANCED_IMPORT_BATCH_DATABASE_COMMIT_FAILED: &str = "メイン DB 反映を確定できませんでした";
    pub const RUN_ENHANCED_IMPORT_BATCH_COMPLETED_STATUS: &str = "ログの取り込みが完了しました";
    pub fn parser_compile_regex_text(name: &dyn Display, err: &dyn Display) -> String {
        format!("固定正規表現が壊れています [{name}]: {err}")
    }
}

pub mod commands {
    use std::fmt::Display;

    pub mod archive {
        use std::fmt::Display;

        pub fn resolve_managed_archive_path_archive_file_invalid(file_name: &dyn Display) -> String {
            format!("不正なアーカイブファイル名です: {file_name}")
        }
        pub const COMPRESS_SINGLE_FILE_TO_OUTPUT_ZSTD_FAILED: &str = "zstd エンコーダーを初期化できませんでした";
        pub const COMPRESS_SINGLE_FILE_TO_OUTPUT_SOURCE_CHANGED: &str = "圧縮中に元ログが短くなったため、圧縮保存を中止しました。";
        pub fn compress_single_file_to_output_file_failed(arg1: &dyn Display) -> String {
            format!("ファイル名を解決できませんでした [{arg1}]")
        }
        pub const COMPRESS_SINGLE_FILE_TO_OUTPUT_TAR_ARCHIVE_FAILED: &str = "tar アーカイブへ追加できませんでした";
        pub const COMPRESS_SINGLE_FILE_TO_OUTPUT_TAR_ARCHIVE_COMMIT_FAILED: &str = "tar アーカイブを確定できませんでした";
        pub const COMPRESS_SINGLE_FILE_TO_OUTPUT_ZSTD_ARCHIVE_COMMIT_FAILED: &str = "zstd アーカイブを確定できませんでした";
        pub const COMPRESS_SINGLE_FILE_TO_OUTPUT_ARCHIVE_SYNCHRONIZE_FAILED: &str = "アーカイブをディスクへ同期できませんでした";
        pub fn collect_source_logs_log_read_failed(err: &dyn Display) -> String {
            format!("Polaris 元ログ内の項目を読み取れませんでした: {err}")
        }
        pub fn build_archive_sync_plan_file_failed(arg1: &dyn Display) -> String {
            format!("ファイル名を解決できませんでした [{arg1}]")
        }
        pub const BUILD_ARCHIVE_SYNC_PLAN_ZSTD_FAILED: &str = "zstd デコーダーを初期化できませんでした";
        pub const BUILD_ARCHIVE_SYNC_PLAN_ZSTD_ENTRY_ENTRY_LIST_READ_FAILED: &str = "zst エントリ一覧を取得できませんでした";
        pub fn build_archive_sync_plan_archive_log_file_missing(arg1: &dyn Display) -> String {
            format!("アーカイブ内にログファイルがありません: {arg1}")
        }
        pub const BUILD_ARCHIVE_SYNC_PLAN_ZSTD_ENTRY_READ_FAILED: &str = "zst エントリを読み取れませんでした";
        pub const BUILD_ARCHIVE_SYNC_PLAN_ARCHIVE_ENTRY_READ_FAILED: &str = "アーカイブエントリのサイズを取得できませんでした";
        pub fn build_archive_sync_plan_zstd_log_archive_update_failed(file_name: &dyn Display) -> String {
            format!("Data の zst を更新しません。元ログが既存アーカイブより小さいためです [{file_name}]")
        }
        pub fn build_archive_sync_plan_zstd_update_failed(file_name: &dyn Display) -> String {
            format!("Data の zst を更新しません。同サイズですが内容が異なります [{file_name}]")
        }
        pub fn build_archive_sync_plan_archive_not_extended(file_name: &dyn Display) -> String {
            format!("Data の zst を更新しません。元ログが既存アーカイブを素直に拡張していません [{file_name}]")
        }
        pub fn is_source_log_exactly_archived_file_failed(arg1: &dyn Display) -> String {
            format!("ファイル名を解決できませんでした [{arg1}]")
        }
        pub fn is_source_log_exactly_archived_log_archive_file_delete_failed(source_name: &dyn Display, archived_name: &dyn Display) -> String {
            format!("元ログ削除候補から除外します。アーカイブ内のファイル名が一致しません [{source_name} != {archived_name}]")
        }
        pub const IS_SOURCE_LOG_EXACTLY_ARCHIVED_ZSTD_FAILED: &str = "zstd デコーダーを初期化できませんでした";
        pub const IS_SOURCE_LOG_EXACTLY_ARCHIVED_ZSTD_ENTRY_ENTRY_LIST_READ_FAILED: &str = "zst エントリ一覧を取得できませんでした";
        pub const IS_SOURCE_LOG_EXACTLY_ARCHIVED_ZSTD_ENTRY_READ_FAILED: &str = "zst エントリを読み取れませんでした";
        pub const IS_SOURCE_LOG_EXACTLY_ARCHIVED_ARCHIVE_ENTRY_READ_FAILED: &str = "アーカイブエントリのサイズを取得できませんでした";
        pub fn collect_directory_size_read_failed(arg1: &dyn Display) -> String {
            format!("メタデータを取得できませんでした [{arg1}]")
        }
        pub fn collect_directory_size_storage_entry_read_failed(err: &dyn Display) -> String {
            format!("ストレージ項目を読み取れませんでした: {err}")
        }
        pub fn replace_file_atomically_failed(arg1: &dyn Display) -> String {
            format!("置き換えに失敗しました [{arg1}]")
        }
        pub fn write_archive_safely_archive_file_failed(arg1: &dyn Display) -> String {
            format!("アーカイブファイル名を解決できませんでした [{arg1}]")
        }
        pub fn write_archive_safely_archive_failed(arg1: &dyn Display) -> String {
            format!("新規アーカイブを最終名へ移動できませんでした [{arg1}]")
        }
        pub const WRITE_ARCHIVE_SAFELY_CONTENT_CHANGED: &str = "既存のアーカイブの内容を保持できないため、更新を中止しました。";
        pub const READ_ARCHIVE_SOURCE_NAME_ZSTD_FAILED: &str = "zstd デコーダーを初期化できませんでした";
        pub const READ_ARCHIVE_SOURCE_NAME_ZSTD_ENTRY_ENTRY_LIST_READ_FAILED: &str = "zst エントリ一覧を取得できませんでした";
        pub fn read_archive_source_name_archive_log_file_missing(arg1: &dyn Display) -> String {
            format!("アーカイブ内にログファイルがありません: {arg1}")
        }
        pub const READ_ARCHIVE_SOURCE_NAME_ZSTD_ENTRY_READ_FAILED: &str = "zst エントリを読み取れませんでした";
        pub const READ_ARCHIVE_SOURCE_NAME_ZSTD_ENTRY_PATH_FAILED: &str = "zst エントリパスを解決できませんでした";
        pub const READ_ARCHIVE_SOURCE_NAME_ARCHIVE_FILE_FAILED: &str = "アーカイブ内のファイル名を解決できませんでした";
        pub const COLLECT_DB_KEYWORD_MARKERS_PREPARE_FAILED: &str = "キーワード抽出クエリを準備できませんでした";
        pub const COLLECT_DB_KEYWORD_MARKERS_FAILED: &str = "キーワード抽出クエリを実行できませんでした";
        pub fn collect_db_keyword_markers_log_failed(err: &dyn Display) -> String {
            format!("ログビューア用キーワードをデコードできませんでした: {err}")
        }
        pub fn emit_log_viewer_chunks_log_read_failed(err: &dyn Display) -> String {
            format!("ログビューア行を読み取れませんでした: {err}")
        }
        pub fn list_archive_files_read_failed(err: &dyn Display) -> String {
            format!("archive 内の項目を読み取れませんでした: {err}")
        }
        pub fn list_archive_files_archive_metadata_read_failed(arg1: &dyn Display, arg2: &dyn Display) -> String {
            format!("archive メタデータを読み取れませんでした [{arg1}]: {arg2}")
        }
        pub fn build_db_hints_log_keyword_read_failed(err: &dyn Display) -> String {
            format!("ログビューア用キーワードを読み込めませんでした: {err}")
        }
        pub fn build_db_hints_log_database_open_failed(arg1: &dyn Display, arg2: &dyn Display) -> String {
            format!("ログビューア用 DB を開けませんでした [{arg1}]: {arg2}")
        }
        pub fn build_db_hints_log_database_path_failed(err: &dyn Display) -> String {
            format!("ログビューア用 DB パスを解決できませんでした: {err}")
        }
        pub const SPAWN_COMPRESSED_LOG_STREAM_ZSTD_FAILED: &str = "zstd デコーダーを初期化できませんでした";
        pub const SPAWN_COMPRESSED_LOG_STREAM_ZSTD_ENTRY_ENTRY_LIST_READ_FAILED: &str = "zst エントリ一覧を取得できませんでした";
        pub fn spawn_compressed_log_stream_archive_log_file_missing(arg1: &dyn Display) -> String {
            format!("アーカイブ内にログファイルがありません: {arg1}")
        }
        pub const SPAWN_COMPRESSED_LOG_STREAM_ZSTD_ENTRY_READ_FAILED: &str = "zst エントリを読み取れませんでした";
        pub fn spawn_compressed_log_stream_log_failed(err: &dyn Display) -> String {
            format!("ログビューアストリーム失敗: {err}")
        }
        pub fn spawn_plain_log_stream_log_failed(err: &dyn Display) -> String {
            format!("ログビューアストリーム失敗: {err}")
        }
        pub fn read_archive_log_viewer_file_missing(file_name: &dyn Display) -> String {
            format!("ファイルが見つかりません: {file_name}")
        }
        pub const OPEN_FOLDER_DIRECTORY_OPEN_FAILED: &str = "フォルダを開けませんでした";
        pub fn get_deletable_source_logs_log_directory_read_failed(err: &dyn Display) -> String {
            format!("ソースログディレクトリの読み取りに失敗しました: {err}")
        }
        pub fn get_deletable_source_logs_log_verify_failed(name: &dyn Display, err: &dyn Display) -> String {
            format!("元ログ削除候補の確認に失敗しました [{name}]: {err}")
        }
        pub const READ_EXTERNAL_LOG_VIEWER_FILE_READ_FAILED: &str = "ファイル名を取得できません。";
        pub fn read_external_log_viewer_log_text(file_name: &dyn Display) -> String {
            format!("対応していないログ形式です: {file_name}")
        }
        pub fn read_external_log_viewer_file_missing(file_path: &dyn Display) -> String {
            format!("ファイルが見つかりません: {file_path}")
        }
        pub fn delete_source_logs_file_invalid(file_name: &dyn Display) -> String {
            format!("不正なファイル名です: {file_name}")
        }
        pub fn delete_source_logs_archive_tar_zstd_missing(file_name: &dyn Display) -> String {
            format!("アーカイブが見つかりません。削除を中止しました: {file_name}.tar.zst")
        }
        pub fn delete_source_logs_log_archive_synchronize_failed(file_name: &dyn Display) -> String {
            format!("元ログの現在内容がアーカイブと一致しません。Data 同期後に再実行してください: {file_name}")
        }
        pub const DELETE_SOURCE_LOGS_SOURCE_DIRECTORY_CHANGED: &str = "ログ読込元が変更されています。元ログの削除一覧を開き直してください。";
    }

    pub mod database {
        use std::fmt::Display;

        pub const SANITIZE_TABLE_NAME_TABLE_INVALID: &str = "テーブル名が不正です";
        pub const SANITIZE_SORT_COLUMN_COLUMN_INVALID: &str = "ソートカラム名が不正です";
        pub fn sanitize_sort_column_column_missing(column_name: &dyn Display) -> String {
            format!("ソートカラムが見つかりません: {column_name}")
        }
        pub const LIST_VISIBLE_OBJECTS_TABLE_PREPARE_FAILED: &str = "テーブル一覧クエリを準備できませんでした";
        pub const LIST_VISIBLE_OBJECTS_TABLE_FAILED: &str = "テーブル一覧クエリを実行できませんでした";
        pub fn list_visible_objects_table_row_decode_failed(err: &dyn Display) -> String {
            format!("テーブル行をデコードできませんでした: {err}")
        }
        pub const OBJECT_EXISTS_TABLE_VERIFY_FAILED: &str = "テーブル存在確認に失敗しました";
        pub fn open_preview_database_registration_table_text(table_name: &dyn Display) -> String {
            format!("プレビュー未登録のテーブルです: {table_name}")
        }
        pub fn open_preview_database_table_missing(table_name: &dyn Display) -> String {
            format!("指定テーブルが見つかりませんでした: {table_name}")
        }
        pub const GET_DB_TABLES_TABLE_REGISTRATION_TEXT: &str = "テーブル説明は未登録です。";
        pub const FETCH_TABLE_DATA_FAILED: &str = "行数カウントに失敗しました";
        pub fn fetch_table_data_prepare_failed(sql: &dyn Display) -> String {
            format!("クエリを準備できませんでした [{sql}]")
        }
        pub const FETCH_TABLE_DATA_COLUMN_REGISTRATION_TEXT: &str = "カラム説明は未登録です。";
        pub const FETCH_TABLE_DATA_TABLE_FAILED: &str = "テーブルデータクエリを実行できませんでした";
        pub const FETCH_TABLE_DATA_TABLE_READ_FAILED: &str = "テーブル行を取得できませんでした";
        pub const FETCH_TABLE_DATA_TABLE_CELL_DECODE_FAILED: &str = "テーブルセルをデコードできませんでした";
        pub const FETCH_TABLE_DATA_TABLE_REGISTRATION_TEXT: &str = "テーブル説明は未登録です。";
    }

    pub mod import {
        use std::fmt::Display;

        pub const FORMAT_DIFF_IMPORT_COMPLETION_ZSTD_ARCHIVE_COMPLETED: &str = "ログの取り込みが完了しました。";
        pub const FORMAT_DIFF_IMPORT_COMPLETION_TEXT: &str = "、ほか";
        pub fn format_diff_import_completion_save_failed(successful_count: &dyn Display, failed_count: &dyn Display, filename_summary: &dyn Display) -> String {
            format!("{successful_count} 件完了、{failed_count} 件失敗（成功分は保存済み）: {filename_summary}")
        }
        pub const BEGIN_ANALYZE_RUN_COMPLETED: &str = "取り込みはすでに実行中です。完了後に再実行してください。";
        pub fn launch_enhanced_import_file_missing(file_name: &dyn Display) -> String {
            format!("ファイルが見つかりません: {file_name}")
        }
        pub fn launch_enhanced_import_completed(total: &dyn Display) -> String {
            format!("{total} 件のログの取り込みが完了しました。")
        }
        pub const LAUNCH_ENHANCED_IMPORT_TEXT: &str = "取り込みを停止しました。今回の解析結果は保存していません。";
        pub const LAUNCH_ENHANCED_IMPORT_ERROR_STATUS: &str = "ログを取り込めませんでした。";
        pub fn launch_enhanced_import_archive_started(total: &dyn Display) -> String {
            format!("{total} 件のログの取り込みを開始しました。")
        }
        pub const LAUNCH_STARTUP_ARCHIVE_IMPORT_SYNCHRONIZE_FAILED: &str = "ログを圧縮保存できませんでした。";
        pub const LAUNCH_STARTUP_ARCHIVE_IMPORT_TEXT: &str = "取り込みを停止しました。今回の解析結果は保存していません。";
        pub const LAUNCH_STARTUP_ARCHIVE_IMPORT_ERROR_STATUS: &str = "ログを取り込めませんでした。";
    }

    pub const GET_ARCHIVE_STORE_DIR_DIRECTORY_MISSING: &str = "Data ディレクトリが見つかりません。";
    pub const GET_SOURCE_LOG_DIR_REGISTRY_MISSING: &str = "ログ読込元が未設定です。設定画面でフォルダを選択してください。";
    pub const GET_DB_PATH_DATABASE_PATH_MISSING: &str = "データベースパスが見つかりません。";
    pub const OPEN_INITIALIZED_MAIN_DB_DATABASE_FAILED: &str = "メイン DB を初期化できませんでした";
    pub fn ensure_parent_dir_database_directory_create_failed(arg1: &dyn Display, err: &dyn Display) -> String {
        format!("データベースディレクトリを作成できませんでした [{arg1}]: {err}")
    }
    pub mod registry {
        pub const EXTRACT_EXE_DISPLAY_NAME_FILE_MISSING: &str = "指定されたファイルが見つかりません。";
        pub const EXTRACT_EXE_DISPLAY_NAME_FILE_DISPLAY_READ_FAILED: &str = "実行ファイルから表示名を取得できませんでした。";
        pub const REGISTER_APP_FILE_MISSING: &str = "指定されたファイルが見つかりません。";
        pub const REGISTER_APP_TEXT: &str = "アプリ名を入力してください。";
        pub const INSERT_APP_RECORD_PATH_REGISTRATION_TEXT: &str = "同じパスのアプリが既に登録されています。";
        pub const INSERT_APP_RECORD_REGISTRATION_FAILED: &str = "アプリの登録に失敗しました";
        pub const DELETE_APP_RECORD_REGISTRATION_FAILED: &str = "アプリの登録解除に失敗しました";
        pub const DELETE_APP_RECORD_MISSING: &str = "該当するアプリが見つかりません。";
        pub const SHOW_APP_IN_FOLDER_FAILED: &str = "ファイルの場所を開けませんでした";
    }

    pub mod settings {
        use std::fmt::Display;

        pub const GET_STARTUP_IMPORT_SETTINGS_LOG_DESTINATION_SAVE_READ_FAILED: &str = "ログ保存先を取得できませんでした。";
        pub const GET_STARTUP_IMPORT_SETTINGS_DATABASE_DESTINATION_SAVE_READ_FAILED: &str = "DB保存先を取得できませんでした。";
        pub const ARCHIVE_LIMIT_MB_TO_BYTES_TEXT: &str = "警告ラインは 1MB～10,485,760MB (10TB) の整数で指定してください";
        pub const ARCHIVE_LIMIT_MB_TO_BYTES_CONVERT_FAILED: &str = "警告ラインをバイト数へ変換できませんでした";
        pub fn persist_management_settings_settings_restore_failed(err: &dyn Display, rollback_errors: &dyn Display) -> String {
            format!("{err}。設定の復元にも失敗しました: {rollback_errors}")
        }
        pub const SAVE_SOURCE_LOG_DIRECTORY_INVALID: &str = "読み取り可能なフォルダを選択してください。";
    }
}

pub mod database {
    pub mod columns {
        pub const SESSIONS_ID_LABEL: &str = "ID";
        pub const SESSIONS_ID_DESCRIPTION: &str = "解析セッションの内部ID";
        pub const SESSIONS_LOG_NAME_LABEL: &str = "元ログ名";
        pub const SESSIONS_LOG_NAME_DESCRIPTION: &str = "解析元になった VRChat ログのファイル名";
        pub const SESSIONS_ACCOUNT_ID_LABEL: &str = "アカウントID";
        pub const SESSIONS_ACCOUNT_ID_DESCRIPTION: &str = "ログに記録された自分の VRChat ユーザーID";
        pub const SESSIONS_ACCOUNT_NAME_LABEL: &str = "アカウント名";
        pub const SESSIONS_ACCOUNT_NAME_DESCRIPTION: &str = "ログ時点での自分の表示名";
        pub const SESSIONS_START_TIME_LABEL: &str = "開始時刻";
        pub const SESSIONS_START_TIME_DESCRIPTION: &str = "このログセッションの開始時刻";
        pub const SESSIONS_END_TIME_LABEL: &str = "終了時刻";
        pub const SESSIONS_END_TIME_DESCRIPTION: &str = "このログセッションの終了時刻";
        pub const VISITS_ID_LABEL: &str = "ID";
        pub const VISITS_ID_DESCRIPTION: &str = "ワールド訪問レコードの内部ID";
        pub const VISITS_SESSION_ID_LABEL: &str = "セッション";
        pub const VISITS_SESSION_ID_DESCRIPTION: &str = "親の解析セッション";
        pub const VISITS_WORLD_NAME_LABEL: &str = "ワールド名";
        pub const VISITS_WORLD_NAME_DESCRIPTION: &str = "訪問先ワールドの表示名";
        pub const VISITS_INSTANCE_ID_LABEL: &str = "インスタンスID";
        pub const VISITS_INSTANCE_ID_DESCRIPTION: &str = "訪問先インスタンスの識別子";
        pub const VISITS_INSTANCE_TYPE_LABEL: &str = "インスタンスタイプ";
        pub const VISITS_INSTANCE_TYPE_DESCRIPTION: &str = "公開区分";
        pub const VISITS_REGION_LABEL: &str = "リージョン";
        pub const VISITS_REGION_DESCRIPTION: &str = "ワールドサーバーのリージョン情報";
        pub const VISITS_JOIN_TIME_LABEL: &str = "Join時刻";
        pub const VISITS_JOIN_TIME_DESCRIPTION: &str = "ワールドへ入った時刻";
        pub const VISITS_LEAVE_TIME_LABEL: &str = "Leave時刻";
        pub const VISITS_LEAVE_TIME_DESCRIPTION: &str = "ワールドを離れた時刻";
        pub const FIND_USERS_VRCHAT_ID_LABEL: &str = "ユーザーID";
        pub const FIND_USERS_VRCHAT_ID_DESCRIPTION: &str = "VRChat の usr_xxx 識別子";
        pub const FIND_USERS_ACCOUNT_NAME_LABEL: &str = "ユーザー名";
        pub const FIND_USERS_ACCOUNT_NAME_DESCRIPTION: &str = "観測時点のプレイヤー表示名";
        pub const WITH_USERS_ID_LABEL: &str = "ID";
        pub const WITH_USERS_ID_DESCRIPTION: &str = "同席レコードの内部ID";
        pub const WITH_USERS_VISIT_ID_LABEL: &str = "Join";
        pub const WITH_USERS_VISIT_ID_DESCRIPTION: &str = "どのワールド訪問中の記録か";
        pub const WITH_USERS_VRCHAT_ID_LABEL: &str = "ユーザーID";
        pub const WITH_USERS_VRCHAT_ID_DESCRIPTION: &str = "プレイヤーの VRChat ID";
        pub const WITH_USERS_IS_SELF_LABEL: &str = "is_self";
        pub const WITH_USERS_IS_SELF_DESCRIPTION: &str = "自分自身の入室記録かどうか";
        pub const WITH_USERS_FRIEND_STATUS_LABEL: &str = "フレンド状態";
        pub const WITH_USERS_FRIEND_STATUS_DESCRIPTION: &str = "訪問時点の推定状態（0: 非フレンド、1: フレンド、2: 判定不能）";
        pub const WITH_USERS_JOIN_TIME_LABEL: &str = "Join時刻";
        pub const WITH_USERS_JOIN_TIME_DESCRIPTION: &str = "そのプレイヤーを観測した開始時刻";
        pub const WITH_USERS_LEAVE_TIME_LABEL: &str = "Leave時刻";
        pub const WITH_USERS_LEAVE_TIME_DESCRIPTION: &str = "そのプレイヤーを観測しなくなった時刻";
        pub const WITH_USERS_DETAIL_ID_LABEL: &str = "ID";
        pub const WITH_USERS_DETAIL_ID_DESCRIPTION: &str = "同席レコードの内部ID";
        pub const WITH_USERS_DETAIL_VISIT_ID_LABEL: &str = "Join";
        pub const WITH_USERS_DETAIL_VISIT_ID_DESCRIPTION: &str = "どのワールド訪問中の記録か";
        pub const WITH_USERS_DETAIL_WORLD_NAME_LABEL: &str = "ワールド名";
        pub const WITH_USERS_DETAIL_WORLD_NAME_DESCRIPTION: &str = "同席していたワールド";
        pub const WITH_USERS_DETAIL_VRCHAT_ID_LABEL: &str = "ユーザーID";
        pub const WITH_USERS_DETAIL_VRCHAT_ID_DESCRIPTION: &str = "プレイヤーの VRChat ID";
        pub const WITH_USERS_DETAIL_USER_NAME_LABEL: &str = "ユーザー名";
        pub const WITH_USERS_DETAIL_USER_NAME_DESCRIPTION: &str = "プレイヤーの表示名";
        pub const WITH_USERS_DETAIL_IS_SELF_LABEL: &str = "is_self";
        pub const WITH_USERS_DETAIL_IS_SELF_DESCRIPTION: &str = "自分自身の入室記録かどうか";
        pub const WITH_USERS_DETAIL_FRIEND_STATUS_LABEL: &str = "フレンド状態";
        pub const WITH_USERS_DETAIL_FRIEND_STATUS_DESCRIPTION: &str = "訪問時点の推定状態（0: 非フレンド、1: フレンド、2: 判定不能）";
        pub const WITH_USERS_DETAIL_JOIN_TIME_LABEL: &str = "Join時刻";
        pub const WITH_USERS_DETAIL_JOIN_TIME_DESCRIPTION: &str = "そのプレイヤーを観測した開始時刻";
        pub const WITH_USERS_DETAIL_LEAVE_TIME_LABEL: &str = "Leave時刻";
        pub const WITH_USERS_DETAIL_LEAVE_TIME_DESCRIPTION: &str = "そのプレイヤーを観測しなくなった時刻";
        pub const VISIT_SUMMARY_VISIT_ID_LABEL: &str = "ID";
        pub const VISIT_SUMMARY_VISIT_ID_DESCRIPTION: &str = "ワールド訪問の内部ID";
        pub const VISIT_SUMMARY_WORLD_NAME_LABEL: &str = "ワールド名";
        pub const VISIT_SUMMARY_WORLD_NAME_DESCRIPTION: &str = "訪問先ワールドの表示名";
        pub const VISIT_SUMMARY_INSTANCE_ID_LABEL: &str = "インスタンスID";
        pub const VISIT_SUMMARY_INSTANCE_ID_DESCRIPTION: &str = "インスタンスの識別子";
        pub const VISIT_SUMMARY_INSTANCE_TYPE_LABEL: &str = "インスタンスタイプ";
        pub const VISIT_SUMMARY_INSTANCE_TYPE_DESCRIPTION: &str = "公開区分";
        pub const VISIT_SUMMARY_REGION_LABEL: &str = "リージョン";
        pub const VISIT_SUMMARY_REGION_DESCRIPTION: &str = "サーバーリージョン";
        pub const VISIT_SUMMARY_JOIN_TIME_LABEL: &str = "Join時刻";
        pub const VISIT_SUMMARY_JOIN_TIME_DESCRIPTION: &str = "入室時刻";
        pub const VISIT_SUMMARY_LEAVE_TIME_LABEL: &str = "Leave時刻";
        pub const VISIT_SUMMARY_LEAVE_TIME_DESCRIPTION: &str = "退室時刻";
        pub const VISIT_SUMMARY_DURATION_SEC_LABEL: &str = "滞在秒数";
        pub const VISIT_SUMMARY_DURATION_SEC_DESCRIPTION: &str = "滞在時間（秒）";
        pub const VISIT_SUMMARY_OTHER_PLAYER_COUNT_LABEL: &str = "他プレイヤー数";
        pub const VISIT_SUMMARY_OTHER_PLAYER_COUNT_DESCRIPTION: &str = "同室していた他プレイヤーの数";
        pub const NOTIFICATIONS_ID_LABEL: &str = "ID";
        pub const NOTIFICATIONS_ID_DESCRIPTION: &str = "通知履歴の内部ID";
        pub const NOTIFICATIONS_NOTIF_TYPE_LABEL: &str = "通知種別";
        pub const NOTIFICATIONS_NOTIF_TYPE_DESCRIPTION: &str = "通知タイプ";
        pub const NOTIFICATIONS_MESSAGE_LABEL: &str = "本文";
        pub const NOTIFICATIONS_MESSAGE_DESCRIPTION: &str = "通知メッセージ本文";
        pub const NOTIFICATIONS_SENDER_NAME_LABEL: &str = "送信者名";
        pub const NOTIFICATIONS_SENDER_NAME_DESCRIPTION: &str = "通知送信者の表示名";
        pub const NOTIFICATIONS_SENDER_USER_ID_LABEL: &str = "送信者ID";
        pub const NOTIFICATIONS_SENDER_USER_ID_DESCRIPTION: &str = "通知送信者のユーザーID";
        pub const NOTIFICATIONS_NOTIF_ID_LABEL: &str = "VRC通知ID";
        pub const NOTIFICATIONS_NOTIF_ID_DESCRIPTION: &str = "VRChat 側の通知識別子";
        pub const NOTIFICATIONS_SESSION_ID_LABEL: &str = "セッション";
        pub const NOTIFICATIONS_SESSION_ID_DESCRIPTION: &str = "通知を受けた解析セッション";
        pub const NOTIFICATIONS_CREATED_AT_LABEL: &str = "作成時刻";
        pub const NOTIFICATIONS_CREATED_AT_DESCRIPTION: &str = "通知側での作成時刻";
        pub const NOTIFICATIONS_RECEIVED_AT_LABEL: &str = "受信時刻";
        pub const NOTIFICATIONS_RECEIVED_AT_DESCRIPTION: &str = "STELLA RECORD が受け取った時刻";
        pub const NOTIFICATIONS_TARGET_WORLD_NAME_LABEL: &str = "遷移先ワールド名";
        pub const NOTIFICATIONS_TARGET_WORLD_NAME_DESCRIPTION: &str = "通知から推定した遷移先ワールド名";
        pub const NOTIFICATIONS_TARGET_INSTANCE_ID_LABEL: &str = "遷移先インスタンスID";
        pub const NOTIFICATIONS_TARGET_INSTANCE_ID_DESCRIPTION: &str = "通知から推定したインスタンス識別子";
        pub const NOTIFICATIONS_TARGET_INSTANCE_TYPE_LABEL: &str = "遷移先インスタンスタイプ";
        pub const NOTIFICATIONS_TARGET_INSTANCE_TYPE_DESCRIPTION: &str = "通知から推定した公開区分";
        pub const NOTIFICATIONS_TARGET_OWNER_LABEL: &str = "遷移先オーナー";
        pub const NOTIFICATIONS_TARGET_OWNER_DESCRIPTION: &str = "通知から推定したインスタンス所有者";
        pub const NOTIFICATIONS_TARGET_REGION_LABEL: &str = "遷移先リージョン";
        pub const NOTIFICATIONS_TARGET_REGION_DESCRIPTION: &str = "通知から推定したリージョン情報";
        pub const SCREENSHOTS_ID_LABEL: &str = "ID";
        pub const SCREENSHOTS_ID_DESCRIPTION: &str = "撮影イベントの内部ID";
        pub const SCREENSHOTS_VISIT_ID_LABEL: &str = "Join";
        pub const SCREENSHOTS_VISIT_ID_DESCRIPTION: &str = "撮影時に滞在していたワールド訪問";
        pub const SCREENSHOTS_SESSION_ID_LABEL: &str = "セッションID";
        pub const SCREENSHOTS_SESSION_ID_DESCRIPTION: &str = "撮影イベントの取り込み元ログセッション";
        pub const SCREENSHOTS_FILE_PATH_LABEL: &str = "ファイルパス";
        pub const SCREENSHOTS_FILE_PATH_DESCRIPTION: &str = "スクリーンショットの保存先フルパス";
        pub const SCREENSHOTS_RESOLUTION_WIDTH_LABEL: &str = "幅";
        pub const SCREENSHOTS_RESOLUTION_WIDTH_DESCRIPTION: &str = "撮影解像度の幅 (px)";
        pub const SCREENSHOTS_RESOLUTION_HEIGHT_LABEL: &str = "高さ";
        pub const SCREENSHOTS_RESOLUTION_HEIGHT_DESCRIPTION: &str = "撮影解像度の高さ (px)";
        pub const SCREENSHOTS_TIMESTAMP_LABEL: &str = "撮影時刻";
        pub const SCREENSHOTS_TIMESTAMP_DESCRIPTION: &str = "スクリーンショットを撮影した時刻";
        pub const SCREENSHOTS_DETAIL_ID_LABEL: &str = "ID";
        pub const SCREENSHOTS_DETAIL_ID_DESCRIPTION: &str = "撮影イベントの内部ID";
        pub const SCREENSHOTS_DETAIL_VISIT_ID_LABEL: &str = "Join";
        pub const SCREENSHOTS_DETAIL_VISIT_ID_DESCRIPTION: &str = "撮影時に滞在していたワールド訪問";
        pub const SCREENSHOTS_DETAIL_WORLD_NAME_LABEL: &str = "ワールド名";
        pub const SCREENSHOTS_DETAIL_WORLD_NAME_DESCRIPTION: &str = "撮影時に滞在していたワールド";
        pub const SCREENSHOTS_DETAIL_FILE_PATH_LABEL: &str = "ファイルパス";
        pub const SCREENSHOTS_DETAIL_FILE_PATH_DESCRIPTION: &str = "スクリーンショットの保存先フルパス";
        pub const SCREENSHOTS_DETAIL_RESOLUTION_WIDTH_LABEL: &str = "幅";
        pub const SCREENSHOTS_DETAIL_RESOLUTION_WIDTH_DESCRIPTION: &str = "撮影解像度の幅 (px)";
        pub const SCREENSHOTS_DETAIL_RESOLUTION_HEIGHT_LABEL: &str = "高さ";
        pub const SCREENSHOTS_DETAIL_RESOLUTION_HEIGHT_DESCRIPTION: &str = "撮影解像度の高さ (px)";
        pub const SCREENSHOTS_DETAIL_TIMESTAMP_LABEL: &str = "撮影時刻";
        pub const SCREENSHOTS_DETAIL_TIMESTAMP_DESCRIPTION: &str = "スクリーンショットを撮影した時刻";
        pub const OSC_ID_LABEL: &str = "ID";
        pub const OSC_ID_DESCRIPTION: &str = "OSCサービスイベントの内部ID";
        pub const OSC_SESSION_ID_LABEL: &str = "セッション";
        pub const OSC_SESSION_ID_DESCRIPTION: &str = "イベントが発生した解析セッション";
        pub const OSC_EVENT_TYPE_LABEL: &str = "イベント種別";
        pub const OSC_EVENT_TYPE_DESCRIPTION: &str = "found (外部ツール検出)";
        pub const OSC_SERVICE_NAME_LABEL: &str = "サービス名";
        pub const OSC_SERVICE_NAME_DESCRIPTION: &str = "OSCサービスの識別名 (例: OyasumiVR)";
        pub const OSC_SERVICE_TYPE_LABEL: &str = "サービス種別";
        pub const OSC_SERVICE_TYPE_DESCRIPTION: &str = "OSC / OSCQuery の区別";
        pub const OSC_IP_ADDRESS_LABEL: &str = "IPアドレス";
        pub const OSC_IP_ADDRESS_DESCRIPTION: &str = "検出時の接続先IPアドレス";
        pub const OSC_PORT_LABEL: &str = "ポート番号";
        pub const OSC_PORT_DESCRIPTION: &str = "OSCサービスのポート番号";
        pub const OSC_TIMESTAMP_LABEL: &str = "検出時刻";
        pub const OSC_TIMESTAMP_DESCRIPTION: &str = "OSCサービスを検出または告知した時刻";
        pub const SUBSCRIPTION_ID_LABEL: &str = "ID";
        pub const SUBSCRIPTION_ID_DESCRIPTION: &str = "サブスクリプション状態の内部ID";
        pub const SUBSCRIPTION_SESSION_ID_LABEL: &str = "セッション";
        pub const SUBSCRIPTION_SESSION_ID_DESCRIPTION: &str = "確認が発生した解析セッション";
        pub const SUBSCRIPTION_IS_ACTIVE_LABEL: &str = "有効フラグ";
        pub const SUBSCRIPTION_IS_ACTIVE_DESCRIPTION: &str = "VRChat+ が有効かどうか";
        pub const SUBSCRIPTION_SUBSCRIPTION_ID_LABEL: &str = "VRC契約ID";
        pub const SUBSCRIPTION_SUBSCRIPTION_ID_DESCRIPTION: &str = "VRChat 側のサブスクリプション識別子 (NULL=無効)";
        pub const SUBSCRIPTION_DESCRIPTION_LABEL: &str = "説明";
        pub const SUBSCRIPTION_DESCRIPTION_DESCRIPTION: &str = "サブスクリプション種別の説明テキスト";
        pub const SUBSCRIPTION_CHECKED_AT_LABEL: &str = "確認時刻";
        pub const SUBSCRIPTION_CHECKED_AT_DESCRIPTION: &str = "サブスクリプション状態を確認した時刻";
        pub const APPS_ID_LABEL: &str = "ID";
        pub const APPS_ID_DESCRIPTION: &str = "連携アプリ登録の内部ID";
        pub const APPS_NAME_LABEL: &str = "アプリ名";
        pub const APPS_NAME_DESCRIPTION: &str = "連携アプリの表示名";
        pub const APPS_DESCRIPTION_LABEL: &str = "説明";
        pub const APPS_DESCRIPTION_DESCRIPTION: &str = "連携アプリの説明文";
        pub const APPS_PATH_LABEL: &str = "パス";
        pub const APPS_PATH_DESCRIPTION: &str = "実行ファイルのパス";
        pub const APPS_ICON_LABEL: &str = "アイコン";
        pub const APPS_ICON_DESCRIPTION: &str = "アイコン画像データ (BLOB)";
        pub const APPS_REGISTERED_AT_LABEL: &str = "登録日時";
        pub const APPS_REGISTERED_AT_DESCRIPTION: &str = "ランチャーへ登録した日時";
    }

    pub mod tables {
        pub const SESSIONS_LABEL: &str = "セッション";
        pub const SESSIONS_DESCRIPTION: &str = "ログファイルに記録されたログイン～ログアウトのセッション情報テーブル";
        pub const SESSIONS_STORAGE: &str = "Main DB";
        pub const VISITS_LABEL: &str = "Join履歴";
        pub const VISITS_DESCRIPTION: &str = "Joinしたインスタンスに紐づくデータテーブル";
        pub const VISITS_STORAGE: &str = "Main DB";
        pub const WITH_USERS_LABEL: &str = "遭遇ユーザー";
        pub const WITH_USERS_DESCRIPTION: &str = "インスタンスごとに出会ったユーザー記録テーブル";
        pub const WITH_USERS_STORAGE: &str = "Main DB";
        pub const FIND_USERS_LABEL: &str = "ユーザー一覧";
        pub const FIND_USERS_DESCRIPTION: &str = "ログから検出したユーザーの一覧テーブル";
        pub const FIND_USERS_STORAGE: &str = "Main DB";
        pub const NOTIFICATIONS_LABEL: &str = "通知";
        pub const NOTIFICATIONS_DESCRIPTION: &str = "インバイトやboop、グループ通知などの履歴テーブル";
        pub const NOTIFICATIONS_STORAGE: &str = "Main DB";
        pub const SCREENSHOTS_LABEL: &str = "写真";
        pub const SCREENSHOTS_DESCRIPTION: &str = "撮影した写真に紐づく関連情報テーブル";
        pub const SCREENSHOTS_STORAGE: &str = "Main DB";
        pub const OSC_LABEL: &str = "OSC";
        pub const OSC_DESCRIPTION: &str = "OSCアプリケーションの関連情報テーブル";
        pub const OSC_STORAGE: &str = "Main DB";
        pub const SUBSCRIPTION_LABEL: &str = "VRChat+加入状態";
        pub const SUBSCRIPTION_DESCRIPTION: &str = "セッションごとのVRChat+加入状態の記録テーブル";
        pub const SUBSCRIPTION_STORAGE: &str = "Main DB";
        pub const APPS_LABEL: &str = "連携アプリ";
        pub const APPS_DESCRIPTION: &str = "ランチャーに登録されたアプリ情報テーブル";
        pub const APPS_STORAGE: &str = "Main DB";
        pub const VISIT_SUMMARY_LABEL: &str = "Join履歴詳細";
        pub const VISIT_SUMMARY_DESCRIPTION: &str = "Join履歴テーブル+ワールド名・滞在時間補完ビュー";
        pub const VISIT_SUMMARY_STORAGE: &str = "Main DB";
        pub const WITH_USERS_DETAIL_LABEL: &str = "遭遇ユーザー詳細";
        pub const WITH_USERS_DETAIL_DESCRIPTION: &str = "遭遇ユーザーテーブル+ワールド名・ユーザー名補完ビュー";
        pub const WITH_USERS_DETAIL_STORAGE: &str = "Main DB";
        pub const SCREENSHOTS_DETAIL_LABEL: &str = "写真詳細";
        pub const SCREENSHOTS_DETAIL_DESCRIPTION: &str = "写真テーブル+ワールド名補完ビュー";
        pub const SCREENSHOTS_DETAIL_STORAGE: &str = "Main DB";
    }
}

pub mod config {
    use std::fmt::Display;

    pub fn create_key_registry_create_failed(path: &dyn Display) -> String {
        format!("レジストリキーを作成できませんでした [{path}]")
    }
    pub const SAVE_POLARIS_SETTING_TO_FAILED: &str = "ArchivePath の書き込みに失敗しました";
    pub const SAVE_POLARIS_SETTING_TO_CAPACITY_THRESHOLD_WRITE_FAILED: &str = "CapacityThresholdBytes の書き込みに失敗しました";
    pub const SAVE_STARTUP_IMPORT_PREFERENCE_LOG_SETTINGS_FAILED: &str = "起動時ログ取り込み設定の書き込みに失敗しました";
    pub const SAVE_STARTUP_IMPORT_PREFERENCE_LOG_SETTINGS_COMMIT_FAILED: &str = "起動時ログ取り込み設定の確定に失敗しました";
    pub const SAVE_STELLARECORD_SETTING_TO_FAILED: &str = "ArchivePath の書き込みに失敗しました";
    pub const SAVE_STELLARECORD_SETTING_TO_DATABASE_PATH_WRITE_FAILED: &str = "DbPath の書き込みに失敗しました";
    pub const SAVE_STELLARECORD_SETTING_TO_STARTUP_ENABLED_WRITE_FAILED: &str = "EnableStartup の書き込みに失敗しました";
    pub const SAVE_STELLARECORD_SETTING_TO_STARTUP_PREFERENCE_WRITE_FAILED: &str = "StartupPreferenceSet の書き込みに失敗しました";
    pub const LOAD_REGISTRY_CATALOG_REGISTRY_DATABASE_PATH_READ_FAILED: &str = "レジストリ読み込み時にデータベースパスを取得できませんでした";
    pub fn load_catalog_from_db_registry_database_open_failed(err: &dyn Display) -> String {
        format!("レジストリ読み込み時にデータベースを開けませんでした: {err}")
    }
    pub fn load_catalog_from_db_registry_prepare_failed(err: &dyn Display) -> String {
        format!("レジストリクエリの準備に失敗しました: {err}")
    }
    pub fn load_catalog_from_db_registry_failed(err: &dyn Display) -> String {
        format!("レジストリクエリの実行に失敗しました: {err}")
    }
    pub const SAVE_SOURCE_LOG_PATH_FAILED: &str = "ログ読込元を保存できませんでした";
}

pub mod backend {
    use std::fmt::Display;

    pub fn run_failed(err: &dyn Display) -> String {
        format!("Tauri アプリケーションの起動に失敗しました: {err}")
    }
}

pub mod platform {
    use std::fmt::Display;

    pub const INSTALL_PANIC_HOOK_FAILED: &str = "場所を特定できませんでした";
    pub const INSTALL_PANIC_HOOK_READ_FAILED: &str = "panic メッセージを取得できませんでした";
    pub fn ensure_single_instance_failed(err: &dyn Display) -> String {
        format!("単一起動ガードを初期化できませんでした。多重起動を防げない可能性があります: {err}")
    }
    pub fn launch_external_process_failed(path: &dyn Display) -> String {
        format!("起動に失敗しました [{path}]")
    }
    pub const SET_STARTUP_ENABLED_OPEN_FAILED: &str = "Run キーを開けませんでした";
    pub const SET_STARTUP_ENABLED_FILE_PATH_READ_FAILED: &str = "自分自身の実行ファイルパスを取得できませんでした";
    pub const APPLY_STARTUP_VALUE_REGISTRATION_FAILED: &str = "自動起動の登録に失敗しました";
    pub const APPLY_STARTUP_VALUE_FAILED: &str = "自動起動の解除に失敗しました";
    pub fn pick_exe_file_dialog_failed(hr: &dyn Display) -> String {
        format!("COM 初期化に失敗しました: {hr}")
    }
    pub fn pick_exe_file_dialog_file_log_create_failed(e: &dyn Display) -> String {
        format!("ファイルダイアログを作成できませんでした: {e}")
    }
    pub const PICK_EXE_FILE_DIALOG_FILE_TEXT: &str = "実行ファイル (*.exe)";
    pub fn pick_exe_file_dialog_settings_failed(e: &dyn Display) -> String {
        format!("フィルター設定に失敗しました: {e}")
    }
    pub fn pick_exe_file_dialog_dialog_options_failed(e: &dyn Display) -> String {
        format!("オプション設定に失敗しました: {e}")
    }
    pub const PICK_EXE_FILE_DIALOG_SHOW_FAILED: &str = "ファイル選択ダイアログを表示できませんでした";
    pub fn pick_exe_file_dialog_result_read_failed(e: &dyn Display) -> String {
        format!("選択結果を取得できませんでした: {e}")
    }
    pub fn pick_exe_file_dialog_file_path_read_failed(e: &dyn Display) -> String {
        format!("ファイルパスを取得できませんでした: {e}")
    }
    pub fn pick_log_files_dialog_failed(hr: &dyn Display) -> String {
        format!("COM 初期化に失敗しました: {hr}")
    }
    pub fn pick_log_files_dialog_file_log_create_failed(e: &dyn Display) -> String {
        format!("ファイルダイアログを作成できませんでした: {e}")
    }
    pub const PICK_LOG_FILES_DIALOG_LOG_TAR_ZSTD_TEXT: &str = "VRChat ログ (*.txt;*.tar.zst)";
    pub const PICK_LOG_FILES_DIALOG_FILE_TEXT: &str = "すべてのファイル (*.*)";
    pub fn pick_log_files_dialog_settings_failed(e: &dyn Display) -> String {
        format!("フィルター設定に失敗しました: {e}")
    }
    pub fn pick_log_files_dialog_dialog_options_failed(e: &dyn Display) -> String {
        format!("オプション設定に失敗しました: {e}")
    }
    pub const PICK_LOG_FILES_DIALOG_SHOW_FAILED: &str = "ログファイル選択ダイアログを表示できませんでした";
    pub fn pick_log_files_dialog_result_read_failed(e: &dyn Display) -> String {
        format!("選択結果を取得できませんでした: {e}")
    }
    pub fn pick_log_files_dialog_read_failed(e: &dyn Display) -> String {
        format!("選択件数を取得できませんでした: {e}")
    }
    pub fn pick_log_files_dialog_selected_item_read_failed(e: &dyn Display) -> String {
        format!("選択項目を取得できませんでした: {e}")
    }
    pub fn pick_log_files_dialog_file_path_read_failed(e: &dyn Display) -> String {
        format!("ファイルパスを取得できませんでした: {e}")
    }
    #[cfg_attr(windows, allow(dead_code))]
    pub const PICK_LOG_FILES_DIALOG_FILE_LOG_FAILED: &str = "このプラットフォームではファイル選択ダイアログを利用できません。";
    pub fn pick_log_source_directory_dialog_initialize_failed(hr: &dyn Display) -> String {
        format!("フォルダ選択の COM 初期化に失敗しました: {hr}")
    }
    pub const PICK_LOG_SOURCE_DIRECTORY_DIALOG_CREATE_FAILED: &str = "フォルダ選択ダイアログを作成できませんでした";
    pub const PICK_LOG_SOURCE_DIRECTORY_DIALOG_OPTIONS_FAILED: &str = "フォルダ選択ダイアログを設定できませんでした";
    pub const PICK_LOG_SOURCE_DIRECTORY_DIALOG_TITLE: &str = "ログの読み込み元を選択";
    pub const PICK_LOG_SOURCE_DIRECTORY_DIALOG_FOLDER_FAILED: &str = "現在のログ読込元を開けませんでした";
    pub const PICK_LOG_SOURCE_DIRECTORY_DIALOG_SHOW_FAILED: &str = "フォルダ選択ダイアログを表示できませんでした";
    pub const PICK_LOG_SOURCE_DIRECTORY_DIALOG_RESULT_FAILED: &str = "選択したフォルダを取得できませんでした";
    pub const SHOW_FILE_IN_FOLDER_FILE_MISSING: &str = "アプリの実行ファイルが見つかりません";
    pub const SHOW_FILE_IN_FOLDER_INITIALIZE_FAILED: &str = "ファイルの場所を開く準備ができませんでした";
    pub const SHOW_FILE_IN_FOLDER_RESOLVE_FAILED: &str = "実行ファイルの場所を確認できませんでした";
    pub const SHOW_FILE_IN_FOLDER_OPEN_FAILED: &str = "エクスプローラーで実行ファイルを選択できませんでした";
}

pub mod utils {
    use std::fmt::Display;

    pub fn command_open_err_open_failed(arg1: &dyn Display) -> String {
        format!("開けませんでした [{arg1}]")
    }
    pub fn command_read_err_read_failed(arg1: &dyn Display) -> String {
        format!("読み取れませんでした [{arg1}]")
    }
    pub fn command_create_err_create_failed(arg1: &dyn Display) -> String {
        format!("作成できませんでした [{arg1}]")
    }
    pub fn command_remove_err_delete_failed(arg1: &dyn Display) -> String {
        format!("削除できませんでした [{arg1}]")
    }
    pub fn get_component_install_dir_registry_open_failed(key_path: &dyn Display, err: &dyn Display) -> String {
        format!("[WARN] レジストリキーを開けませんでした [{key_path}]: {err}")
    }
    pub fn get_component_install_dir_registry_read_failed(key_path: &dyn Display, err: &dyn Display) -> String {
        format!("[WARN] レジストリ値を読み取れませんでした [{key_path}\\InstallLocation]: {err}")
    }
    pub fn get_component_install_dir_missing(arg1: &dyn Display) -> String {
        format!("[WARN] インストール先が存在しません [{arg1}]")
    }
    pub fn get_stellarecord_data_dir_directory_create_failed(arg1: &dyn Display, arg2: &dyn Display) -> String {
        format!("[WARN] Data ディレクトリを作成できませんでした [{arg1}]: {arg2}")
    }
    pub const APPEND_LOG_MISSING: &str = "StellaRecord のインストール先が見つかりません";
    pub fn log_msg_log_failed(level: &dyn Display, msg: &dyn Display, err: &dyn Display) -> String {
        format!("[{level}] {msg} (ログ退避にも失敗: {err})")
    }
    pub fn emit_event_warn_event_failed(event_name: &dyn Display, err: &dyn Display) -> String {
        format!("イベント送信に失敗しました [{event_name}]: {err}")
    }
}
