#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    // ── sanitize_table_name ──

    #[test]
    fn sanitize_accepts_valid_names() {
        assert_eq!(sanitize_table_name("sessions").unwrap(), "sessions");
        assert_eq!(
            sanitize_table_name("with_users_detail").unwrap(),
            "with_users_detail"
        );
        assert_eq!(sanitize_table_name("table1").unwrap(), "table1");
    }

    #[test]
    fn sanitize_rejects_injection_attempts() {
        assert!(sanitize_table_name("").is_err());
        assert!(sanitize_table_name("users; DROP TABLE x").is_err());
        assert!(sanitize_table_name("users--").is_err());
        assert!(sanitize_table_name("users WHERE 1=1").is_err());
        assert!(sanitize_table_name("テーブル").is_err());
    }

    // ── get_table_comment / get_column_comment ──

    #[test]
    fn table_comment_lookup() {
        assert!(get_table_comment("sessions").is_some());
        assert!(get_table_comment("nonexistent_table").is_none());
    }

    #[test]
    fn column_comment_lookup() {
        assert!(get_column_comment("sessions", "log_name").is_some());
        assert!(get_column_comment("screenshots", "session_id").is_some());
        assert!(get_column_comment("sessions", "no_such_column").is_none());
        assert!(get_column_comment("no_such_table", "log_name").is_none());
    }

    #[test]
    fn sanitize_sort_column_accepts_registered_column() {
        assert_eq!(
            sanitize_sort_column("sessions", "log_name").unwrap(),
            "log_name"
        );
    }

    #[test]
    fn sanitize_sort_column_rejects_unknown_or_injected_column() {
        assert!(sanitize_sort_column("sessions", "no_such_column").is_err());
        assert!(sanitize_sort_column("sessions", "log_name DESC").is_err());
        assert!(sanitize_sort_column("sessions", "名前").is_err());
    }

    // ── object_exists ──

    #[test]
    fn object_exists_for_table_and_view() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE foo (id INTEGER);
             CREATE VIEW bar AS SELECT * FROM foo;",
        )
        .unwrap();
        assert!(object_exists(&conn, "foo").unwrap());
        assert!(object_exists(&conn, "bar").unwrap());
        assert!(!object_exists(&conn, "baz").unwrap());
    }

    // ── list_visible_objects (一時 DB ファイル) ──

    #[test]
    fn list_visible_objects_filters_to_registered() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("test.db");
        let conn = Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE sessions (id INTEGER);
             CREATE TABLE visits (id INTEGER);
             CREATE TABLE unregistered_table (id INTEGER);",
        )
        .unwrap();
        drop(conn);

        let visible = list_visible_objects(&db_path).unwrap();
        // TABLE_COMMENTS 登録順で、登録済みのもののみ
        assert!(visible.contains(&"sessions".to_string()));
        assert!(visible.contains(&"visits".to_string()));
        assert!(!visible.contains(&"unregistered_table".to_string()));
    }

    // ── fetch_table_data (インメモリ DB) ──

    fn seed_sessions(conn: &Connection) {
        conn.execute_batch(
            "CREATE TABLE sessions (
                id INTEGER PRIMARY KEY, log_name TEXT, account_id TEXT,
                account_name TEXT, start_time DATETIME, end_time DATETIME
            );
            INSERT INTO sessions (log_name, account_name, start_time) VALUES ('a.txt', 'User1', '2025-05-01');
            INSERT INTO sessions (log_name, account_name, start_time) VALUES ('b.txt', 'User2', '2025-05-02');
            INSERT INTO sessions (log_name, account_name, start_time) VALUES ('c.txt', 'User3', '2025-05-03');",
        )
        .unwrap();
    }

    #[test]
    fn fetch_returns_rows_and_metadata() {
        let conn = Connection::open_in_memory().unwrap();
        seed_sessions(&conn);

        let data = fetch_table_data(&conn, "sessions", "Main DB", None, None, None).unwrap();
        assert_eq!(data.total_rows, 3);
        assert_eq!(data.rows.len(), 3);
        assert_eq!(data.name, "sessions");
        // 登録済みラベルが付与される
        assert!(!data.label.is_empty());
        assert!(data.columns.iter().any(|c| c.name == "log_name"));
    }

    #[test]
    fn fetch_explicit_sort_ascending() {
        let conn = Connection::open_in_memory().unwrap();
        seed_sessions(&conn);

        let data = fetch_table_data(
            &conn,
            "sessions",
            "Main DB",
            None,
            Some("account_name".to_string()),
            Some("asc".to_string()),
        )
        .unwrap();
        let name_idx = data
            .columns
            .iter()
            .position(|c| c.name == "account_name")
            .unwrap();
        assert_eq!(data.rows[0][name_idx], "User1");
        assert_eq!(data.rows[2][name_idx], "User3");
    }

    #[test]
    fn fetch_explicit_sort_descending() {
        let conn = Connection::open_in_memory().unwrap();
        seed_sessions(&conn);

        let data = fetch_table_data(
            &conn,
            "sessions",
            "Main DB",
            None,
            Some("account_name".to_string()),
            Some("desc".to_string()),
        )
        .unwrap();
        let name_idx = data
            .columns
            .iter()
            .position(|c| c.name == "account_name")
            .unwrap();
        assert_eq!(data.rows[0][name_idx], "User3");
    }

    #[test]
    fn fetch_rejects_unknown_sort_column() {
        let conn = Connection::open_in_memory().unwrap();
        seed_sessions(&conn);

        let err = fetch_table_data(
            &conn,
            "sessions",
            "Main DB",
            None,
            Some("missing_column".to_string()),
            Some("asc".to_string()),
        )
        .unwrap_err();
        assert!(err.contains("ソートカラムが見つかりません"));
    }

    #[test]
    fn fetch_formats_null_and_blob() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(
            "CREATE TABLE apps (id INTEGER PRIMARY KEY, name TEXT, description TEXT, path TEXT, icon BLOB);
             INSERT INTO apps (name, description, path, icon) VALUES ('App', NULL, '/p', x'0102');",
        )
        .unwrap();

        let data = fetch_table_data(&conn, "apps", "Main DB", None, None, None).unwrap();
        let desc_idx = data
            .columns
            .iter()
            .position(|c| c.name == "description")
            .unwrap();
        let icon_idx = data.columns.iter().position(|c| c.name == "icon").unwrap();
        assert_eq!(data.rows[0][desc_idx], "NULL");
        assert_eq!(data.rows[0][icon_idx], "<BLOB>");
    }

    #[test]
    fn fetch_pagination_second_page() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute("CREATE TABLE apps (id INTEGER PRIMARY KEY, name TEXT, description TEXT, path TEXT, icon BLOB)", []).unwrap();
        for i in 0..600 {
            conn.execute(
                "INSERT INTO apps (name, path) VALUES (?1, ?2)",
                rusqlite::params![format!("App{i}"), format!("/p{i}")],
            )
            .unwrap();
        }

        let page0 = fetch_table_data(&conn, "apps", "Main DB", Some(0), None, None).unwrap();
        assert_eq!(page0.total_rows, 600);
        assert_eq!(page0.rows.len(), 500);

        let page1 = fetch_table_data(&conn, "apps", "Main DB", Some(1), None, None).unwrap();
        assert_eq!(page1.total_rows, 600);
        assert_eq!(page1.rows.len(), 100);
    }

    #[test]
    fn fetch_uses_storage_label_for_unregistered_table() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute("CREATE TABLE custom (id INTEGER PRIMARY KEY)", [])
            .unwrap();

        let data = fetch_table_data(&conn, "custom", "Custom Store", None, None, None).unwrap();
        assert_eq!(data.storage, "Custom Store");
        assert_eq!(data.label, "custom");
    }

    #[test]
    fn fetch_table_data_covers_all_production_tables_views_and_sortable_columns() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("production_schema.db");
        let conn = Connection::open(&db_path).unwrap();
        crate::analyze::init_main_db(&conn).unwrap();

        conn.execute_batch(
            "INSERT INTO sessions (log_name, account_id, account_name, start_time, end_time)
             VALUES ('output_log_2026-10-08_12-00-00.txt', 'usr_self', 'SelfUser', '2026-10-08 12:00:00', '2026-10-08 12:30:00');
             INSERT INTO imported_logs (log_name, content_sha256, content_size, parser_version)
             VALUES ('output_log_2026-10-08_12-00-00.txt', zeroblob(32), 100, 3);
             INSERT INTO visits (session_id, world_name, instance_id, instance_type, region, join_time, leave_time)
             VALUES (1, 'Test World', '12345', 'public', 'jp', '2026-10-08 12:05:00', '2026-10-08 12:20:00');
             INSERT INTO find_users (vrchat_id, account_name) VALUES ('usr_other', 'OtherUser');
             INSERT INTO with_users (visit_id, vrchat_id, is_self, friend_status, join_time, leave_time)
             VALUES (1, 'usr_other', 0, 1, '2026-10-08 12:06:00', '2026-10-08 12:15:00');
             INSERT INTO notifications (session_id, notif_id, notif_type, sender_user_id, sender_name, message, created_at, received_at)
             VALUES (1, 'not_1', 'invite', 'usr_other', 'OtherUser', 'Hello', '2026-10-08 12:07:00', '2026-10-08 12:07:01');
             INSERT INTO screenshots (visit_id, session_id, file_path, resolution_width, resolution_height, timestamp)
             VALUES (1, 1, 'C:\\Pics\\shot.png', 1920, 1080, '2026-10-08 12:08:00');
             INSERT INTO osc (session_id, event_type, service_name, service_type, ip_address, port, timestamp)
             VALUES (1, 'found', 'OyasumiVR', '_osc._udp', '127.0.0.1', 9000, '2026-10-08 12:09:00');
             INSERT INTO subscription (session_id, is_active, subscription_id, description, checked_at)
             VALUES (1, 1, 'vrchatplus-monthly', 'VRC+', '2026-10-08 12:10:00');
             INSERT INTO apps (name, description, path, icon)
             VALUES ('AppA', 'First', 'C:\\Apps\\a.exe', x'8950'), ('AppB', 'Second', 'C:\\Apps\\b.exe', NULL);",
        )
        .unwrap();

        let visible = list_visible_objects(&db_path).unwrap();
        assert_eq!(visible.len(), TABLE_COMMENTS.len());
        assert!(!visible.contains(&"imported_logs".to_string()));
        assert!(visible.contains(&"apps".to_string()));

        let unregistered_desc = crate::messages::commands::database::FETCH_TABLE_DATA_COLUMN_REGISTRATION_TEXT;
        for table_name in &visible {
            let initial_result = fetch_table_data(&conn, table_name, "Main DB", None, None, None);
            assert!(initial_result.is_ok(), "{table_name} の初期取得に失敗: {:?}", initial_result.err());
            let initial = initial_result.unwrap();
            assert!(initial.total_rows >= 1, "{table_name} にテストデータがありません");
            for column in &initial.columns {
                assert_ne!(
                    column.description, unregistered_desc,
                    "{table_name}.{} のカラムメタデータが未登録です",
                    column.name
                );
                for dir in ["asc", "desc"] {
                    let sorted_result = fetch_table_data(
                        &conn,
                        table_name,
                        "Main DB",
                        Some(0),
                        Some(column.name.clone()),
                        Some(dir.to_string()),
                    );
                    assert!(
                        sorted_result.is_ok(),
                        "{table_name}.{} ({dir}) のソートに失敗: {:?}",
                        column.name,
                        sorted_result.err()
                    );
                    assert_eq!(sorted_result.unwrap().total_rows, initial.total_rows);
                }
            }
        }

        let apps_asc = fetch_table_data(&conn, "apps", "Main DB", Some(0), Some("id".to_string()), Some("asc".to_string())).unwrap();
        let apps_desc = fetch_table_data(&conn, "apps", "Main DB", Some(0), Some("id".to_string()), Some("desc".to_string())).unwrap();
        assert!(apps_asc.columns.iter().any(|col| col.name == "id" && col.label == "ID"));
        assert!(apps_asc.columns.iter().any(|col| col.name == "registered_at" && col.label == "登録日時"));
        assert_eq!(apps_asc.rows[0][0], "1");
        assert_eq!(apps_desc.rows[0][0], "2");
    }

    #[test]
    fn fetch_pagination_handles_exact_page_size_boundaries() {
        for (total, expected_page0, expected_page1) in [(0_u32, 0_usize, 0_usize), (499, 499, 0), (500, 500, 0), (501, 500, 1)] {
            let conn = Connection::open_in_memory().unwrap();
            crate::analyze::init_main_db(&conn).unwrap();
            for index in 0..total {
                conn.execute(
                    "INSERT INTO apps (name, path) VALUES (?1, ?2)",
                    rusqlite::params![format!("App{index:04}"), format!("C:\\Apps\\app_{index}.exe")],
                )
                .unwrap();
            }

            let page0 = fetch_table_data(&conn, "apps", "Main DB", Some(0), Some("id".to_string()), Some("asc".to_string())).unwrap();
            let page1 = fetch_table_data(&conn, "apps", "Main DB", Some(1), Some("id".to_string()), Some("asc".to_string())).unwrap();
            let overflow = fetch_table_data(&conn, "apps", "Main DB", Some(u32::MAX), Some("id".to_string()), Some("asc".to_string())).unwrap();

            assert_eq!(page0.total_rows, total);
            assert_eq!(page0.rows.len(), expected_page0);
            assert_eq!(page1.total_rows, total);
            assert_eq!(page1.rows.len(), expected_page1);
            assert_eq!(overflow.total_rows, total);
            assert!(overflow.rows.is_empty());
        }
    }
}
