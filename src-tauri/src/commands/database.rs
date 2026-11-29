//! Frontendプレビューパネル用の読み取り専用データベーステーブルブラウザ。
//!
//! このモジュールの定数（`TABLE_COMMENTS`、テーブルごとのcolumn配列）は生の
//! `SQLite` schema名を日本語の表示ラベルにマッピングし、TypeScript に
//! 表示文字列をハードコードせずにフレンドリーなテーブルブラウザを描画可能にする。

use std::path::Path;

use crate::models::{DbColumnMeta, DbTableSummary, TableData};
use crate::utils;

use super::get_db_path;

/// プレビュー可能なテーブルcolumn1件の表示用メタデータ。
#[derive(Clone, Copy)]
struct ColumnComment {
    name: &'static str,
    label: &'static str,
    description: &'static str,
}

/// プレビュー可能なデータベーステーブル1件の表示用メタデータ。
#[derive(Clone, Copy)]
struct TableComment {
    name: &'static str,
    label: &'static str,
    description: &'static str,
    storage: &'static str,
    columns: &'static [ColumnComment],
    default_sort: Option<(&'static str, &'static str)>,
    is_view: bool,
}

const SESSIONS_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::SESSIONS_ID_LABEL, description: crate::messages::database::columns::SESSIONS_ID_DESCRIPTION },
    ColumnComment { name: "log_name", label: crate::messages::database::columns::SESSIONS_LOG_NAME_LABEL, description: crate::messages::database::columns::SESSIONS_LOG_NAME_DESCRIPTION },
    ColumnComment { name: "account_id", label: crate::messages::database::columns::SESSIONS_ACCOUNT_ID_LABEL, description: crate::messages::database::columns::SESSIONS_ACCOUNT_ID_DESCRIPTION },
    ColumnComment { name: "account_name", label: crate::messages::database::columns::SESSIONS_ACCOUNT_NAME_LABEL, description: crate::messages::database::columns::SESSIONS_ACCOUNT_NAME_DESCRIPTION },
    ColumnComment { name: "start_time", label: crate::messages::database::columns::SESSIONS_START_TIME_LABEL, description: crate::messages::database::columns::SESSIONS_START_TIME_DESCRIPTION },
    ColumnComment { name: "end_time", label: crate::messages::database::columns::SESSIONS_END_TIME_LABEL, description: crate::messages::database::columns::SESSIONS_END_TIME_DESCRIPTION },
];

const VISITS_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::VISITS_ID_LABEL, description: crate::messages::database::columns::VISITS_ID_DESCRIPTION },
    ColumnComment { name: "session_id", label: crate::messages::database::columns::VISITS_SESSION_ID_LABEL, description: crate::messages::database::columns::VISITS_SESSION_ID_DESCRIPTION },
    ColumnComment { name: "world_name", label: crate::messages::database::columns::VISITS_WORLD_NAME_LABEL, description: crate::messages::database::columns::VISITS_WORLD_NAME_DESCRIPTION },
    ColumnComment { name: "instance_id", label: crate::messages::database::columns::VISITS_INSTANCE_ID_LABEL, description: crate::messages::database::columns::VISITS_INSTANCE_ID_DESCRIPTION },
    ColumnComment { name: "instance_type", label: crate::messages::database::columns::VISITS_INSTANCE_TYPE_LABEL, description: crate::messages::database::columns::VISITS_INSTANCE_TYPE_DESCRIPTION },
    ColumnComment { name: "region", label: crate::messages::database::columns::VISITS_REGION_LABEL, description: crate::messages::database::columns::VISITS_REGION_DESCRIPTION },
    ColumnComment { name: "join_time", label: crate::messages::database::columns::VISITS_JOIN_TIME_LABEL, description: crate::messages::database::columns::VISITS_JOIN_TIME_DESCRIPTION },
    ColumnComment { name: "leave_time", label: crate::messages::database::columns::VISITS_LEAVE_TIME_LABEL, description: crate::messages::database::columns::VISITS_LEAVE_TIME_DESCRIPTION },
];

const FIND_USERS_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "vrchat_id", label: crate::messages::database::columns::FIND_USERS_VRCHAT_ID_LABEL, description: crate::messages::database::columns::FIND_USERS_VRCHAT_ID_DESCRIPTION },
    ColumnComment { name: "account_name", label: crate::messages::database::columns::FIND_USERS_ACCOUNT_NAME_LABEL, description: crate::messages::database::columns::FIND_USERS_ACCOUNT_NAME_DESCRIPTION },
];

const WITH_USERS_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::WITH_USERS_ID_LABEL, description: crate::messages::database::columns::WITH_USERS_ID_DESCRIPTION },
    ColumnComment { name: "visit_id", label: crate::messages::database::columns::WITH_USERS_VISIT_ID_LABEL, description: crate::messages::database::columns::WITH_USERS_VISIT_ID_DESCRIPTION },
    ColumnComment { name: "vrchat_id", label: crate::messages::database::columns::WITH_USERS_VRCHAT_ID_LABEL, description: crate::messages::database::columns::WITH_USERS_VRCHAT_ID_DESCRIPTION },
    ColumnComment { name: "is_self", label: crate::messages::database::columns::WITH_USERS_IS_SELF_LABEL, description: crate::messages::database::columns::WITH_USERS_IS_SELF_DESCRIPTION },
    ColumnComment { name: "friend_status", label: crate::messages::database::columns::WITH_USERS_FRIEND_STATUS_LABEL, description: crate::messages::database::columns::WITH_USERS_FRIEND_STATUS_DESCRIPTION },
    ColumnComment { name: "join_time", label: crate::messages::database::columns::WITH_USERS_JOIN_TIME_LABEL, description: crate::messages::database::columns::WITH_USERS_JOIN_TIME_DESCRIPTION },
    ColumnComment { name: "leave_time", label: crate::messages::database::columns::WITH_USERS_LEAVE_TIME_LABEL, description: crate::messages::database::columns::WITH_USERS_LEAVE_TIME_DESCRIPTION },
];

const WITH_USERS_DETAIL_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::WITH_USERS_DETAIL_ID_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_ID_DESCRIPTION },
    ColumnComment { name: "visit_id", label: crate::messages::database::columns::WITH_USERS_DETAIL_VISIT_ID_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_VISIT_ID_DESCRIPTION },
    ColumnComment { name: "world_name", label: crate::messages::database::columns::WITH_USERS_DETAIL_WORLD_NAME_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_WORLD_NAME_DESCRIPTION },
    ColumnComment { name: "vrchat_id", label: crate::messages::database::columns::WITH_USERS_DETAIL_VRCHAT_ID_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_VRCHAT_ID_DESCRIPTION },
    ColumnComment { name: "user_name", label: crate::messages::database::columns::WITH_USERS_DETAIL_USER_NAME_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_USER_NAME_DESCRIPTION },
    ColumnComment { name: "is_self", label: crate::messages::database::columns::WITH_USERS_DETAIL_IS_SELF_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_IS_SELF_DESCRIPTION },
    ColumnComment { name: "friend_status", label: crate::messages::database::columns::WITH_USERS_DETAIL_FRIEND_STATUS_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_FRIEND_STATUS_DESCRIPTION },
    ColumnComment { name: "join_time", label: crate::messages::database::columns::WITH_USERS_DETAIL_JOIN_TIME_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_JOIN_TIME_DESCRIPTION },
    ColumnComment { name: "leave_time", label: crate::messages::database::columns::WITH_USERS_DETAIL_LEAVE_TIME_LABEL, description: crate::messages::database::columns::WITH_USERS_DETAIL_LEAVE_TIME_DESCRIPTION },
];

const VISIT_SUMMARY_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "visit_id", label: crate::messages::database::columns::VISIT_SUMMARY_VISIT_ID_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_VISIT_ID_DESCRIPTION },
    ColumnComment { name: "world_name", label: crate::messages::database::columns::VISIT_SUMMARY_WORLD_NAME_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_WORLD_NAME_DESCRIPTION },
    ColumnComment { name: "instance_id", label: crate::messages::database::columns::VISIT_SUMMARY_INSTANCE_ID_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_INSTANCE_ID_DESCRIPTION },
    ColumnComment { name: "instance_type", label: crate::messages::database::columns::VISIT_SUMMARY_INSTANCE_TYPE_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_INSTANCE_TYPE_DESCRIPTION },
    ColumnComment { name: "region", label: crate::messages::database::columns::VISIT_SUMMARY_REGION_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_REGION_DESCRIPTION },
    ColumnComment { name: "join_time", label: crate::messages::database::columns::VISIT_SUMMARY_JOIN_TIME_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_JOIN_TIME_DESCRIPTION },
    ColumnComment { name: "leave_time", label: crate::messages::database::columns::VISIT_SUMMARY_LEAVE_TIME_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_LEAVE_TIME_DESCRIPTION },
    ColumnComment { name: "duration_sec", label: crate::messages::database::columns::VISIT_SUMMARY_DURATION_SEC_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_DURATION_SEC_DESCRIPTION },
    ColumnComment { name: "other_player_count", label: crate::messages::database::columns::VISIT_SUMMARY_OTHER_PLAYER_COUNT_LABEL, description: crate::messages::database::columns::VISIT_SUMMARY_OTHER_PLAYER_COUNT_DESCRIPTION },
];

const NOTIFICATIONS_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::NOTIFICATIONS_ID_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_ID_DESCRIPTION },
    ColumnComment { name: "notif_type", label: crate::messages::database::columns::NOTIFICATIONS_NOTIF_TYPE_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_NOTIF_TYPE_DESCRIPTION },
    ColumnComment { name: "message", label: crate::messages::database::columns::NOTIFICATIONS_MESSAGE_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_MESSAGE_DESCRIPTION },
    ColumnComment { name: "sender_name", label: crate::messages::database::columns::NOTIFICATIONS_SENDER_NAME_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_SENDER_NAME_DESCRIPTION },
    ColumnComment { name: "sender_user_id", label: crate::messages::database::columns::NOTIFICATIONS_SENDER_USER_ID_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_SENDER_USER_ID_DESCRIPTION },
    ColumnComment { name: "notif_id", label: crate::messages::database::columns::NOTIFICATIONS_NOTIF_ID_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_NOTIF_ID_DESCRIPTION },
    ColumnComment { name: "session_id", label: crate::messages::database::columns::NOTIFICATIONS_SESSION_ID_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_SESSION_ID_DESCRIPTION },
    ColumnComment { name: "created_at", label: crate::messages::database::columns::NOTIFICATIONS_CREATED_AT_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_CREATED_AT_DESCRIPTION },
    ColumnComment { name: "received_at", label: crate::messages::database::columns::NOTIFICATIONS_RECEIVED_AT_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_RECEIVED_AT_DESCRIPTION },
    ColumnComment { name: "target_world_name", label: crate::messages::database::columns::NOTIFICATIONS_TARGET_WORLD_NAME_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_TARGET_WORLD_NAME_DESCRIPTION },
    ColumnComment { name: "target_instance_id", label: crate::messages::database::columns::NOTIFICATIONS_TARGET_INSTANCE_ID_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_TARGET_INSTANCE_ID_DESCRIPTION },
    ColumnComment { name: "target_instance_type", label: crate::messages::database::columns::NOTIFICATIONS_TARGET_INSTANCE_TYPE_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_TARGET_INSTANCE_TYPE_DESCRIPTION },
    ColumnComment { name: "target_owner", label: crate::messages::database::columns::NOTIFICATIONS_TARGET_OWNER_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_TARGET_OWNER_DESCRIPTION },
    ColumnComment { name: "target_region", label: crate::messages::database::columns::NOTIFICATIONS_TARGET_REGION_LABEL, description: crate::messages::database::columns::NOTIFICATIONS_TARGET_REGION_DESCRIPTION },
];

const SCREENSHOTS_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::SCREENSHOTS_ID_LABEL, description: crate::messages::database::columns::SCREENSHOTS_ID_DESCRIPTION },
    ColumnComment { name: "visit_id", label: crate::messages::database::columns::SCREENSHOTS_VISIT_ID_LABEL, description: crate::messages::database::columns::SCREENSHOTS_VISIT_ID_DESCRIPTION },
    ColumnComment { name: "session_id", label: crate::messages::database::columns::SCREENSHOTS_SESSION_ID_LABEL, description: crate::messages::database::columns::SCREENSHOTS_SESSION_ID_DESCRIPTION },
    ColumnComment { name: "file_path", label: crate::messages::database::columns::SCREENSHOTS_FILE_PATH_LABEL, description: crate::messages::database::columns::SCREENSHOTS_FILE_PATH_DESCRIPTION },
    ColumnComment { name: "resolution_width", label: crate::messages::database::columns::SCREENSHOTS_RESOLUTION_WIDTH_LABEL, description: crate::messages::database::columns::SCREENSHOTS_RESOLUTION_WIDTH_DESCRIPTION },
    ColumnComment { name: "resolution_height", label: crate::messages::database::columns::SCREENSHOTS_RESOLUTION_HEIGHT_LABEL, description: crate::messages::database::columns::SCREENSHOTS_RESOLUTION_HEIGHT_DESCRIPTION },
    ColumnComment { name: "timestamp", label: crate::messages::database::columns::SCREENSHOTS_TIMESTAMP_LABEL, description: crate::messages::database::columns::SCREENSHOTS_TIMESTAMP_DESCRIPTION },
];

const SCREENSHOTS_DETAIL_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::SCREENSHOTS_DETAIL_ID_LABEL, description: crate::messages::database::columns::SCREENSHOTS_DETAIL_ID_DESCRIPTION },
    ColumnComment { name: "visit_id", label: crate::messages::database::columns::SCREENSHOTS_DETAIL_VISIT_ID_LABEL, description: crate::messages::database::columns::SCREENSHOTS_DETAIL_VISIT_ID_DESCRIPTION },
    ColumnComment { name: "world_name", label: crate::messages::database::columns::SCREENSHOTS_DETAIL_WORLD_NAME_LABEL, description: crate::messages::database::columns::SCREENSHOTS_DETAIL_WORLD_NAME_DESCRIPTION },
    ColumnComment { name: "file_path", label: crate::messages::database::columns::SCREENSHOTS_DETAIL_FILE_PATH_LABEL, description: crate::messages::database::columns::SCREENSHOTS_DETAIL_FILE_PATH_DESCRIPTION },
    ColumnComment { name: "resolution_width", label: crate::messages::database::columns::SCREENSHOTS_DETAIL_RESOLUTION_WIDTH_LABEL, description: crate::messages::database::columns::SCREENSHOTS_DETAIL_RESOLUTION_WIDTH_DESCRIPTION },
    ColumnComment { name: "resolution_height", label: crate::messages::database::columns::SCREENSHOTS_DETAIL_RESOLUTION_HEIGHT_LABEL, description: crate::messages::database::columns::SCREENSHOTS_DETAIL_RESOLUTION_HEIGHT_DESCRIPTION },
    ColumnComment { name: "timestamp", label: crate::messages::database::columns::SCREENSHOTS_DETAIL_TIMESTAMP_LABEL, description: crate::messages::database::columns::SCREENSHOTS_DETAIL_TIMESTAMP_DESCRIPTION },
];

const OSC_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::OSC_ID_LABEL, description: crate::messages::database::columns::OSC_ID_DESCRIPTION },
    ColumnComment { name: "session_id", label: crate::messages::database::columns::OSC_SESSION_ID_LABEL, description: crate::messages::database::columns::OSC_SESSION_ID_DESCRIPTION },
    ColumnComment { name: "event_type", label: crate::messages::database::columns::OSC_EVENT_TYPE_LABEL, description: crate::messages::database::columns::OSC_EVENT_TYPE_DESCRIPTION },
    ColumnComment { name: "service_name", label: crate::messages::database::columns::OSC_SERVICE_NAME_LABEL, description: crate::messages::database::columns::OSC_SERVICE_NAME_DESCRIPTION },
    ColumnComment { name: "service_type", label: crate::messages::database::columns::OSC_SERVICE_TYPE_LABEL, description: crate::messages::database::columns::OSC_SERVICE_TYPE_DESCRIPTION },
    ColumnComment { name: "ip_address", label: crate::messages::database::columns::OSC_IP_ADDRESS_LABEL, description: crate::messages::database::columns::OSC_IP_ADDRESS_DESCRIPTION },
    ColumnComment { name: "port", label: crate::messages::database::columns::OSC_PORT_LABEL, description: crate::messages::database::columns::OSC_PORT_DESCRIPTION },
    ColumnComment { name: "timestamp", label: crate::messages::database::columns::OSC_TIMESTAMP_LABEL, description: crate::messages::database::columns::OSC_TIMESTAMP_DESCRIPTION },
];

const SUBSCRIPTION_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::SUBSCRIPTION_ID_LABEL, description: crate::messages::database::columns::SUBSCRIPTION_ID_DESCRIPTION },
    ColumnComment { name: "session_id", label: crate::messages::database::columns::SUBSCRIPTION_SESSION_ID_LABEL, description: crate::messages::database::columns::SUBSCRIPTION_SESSION_ID_DESCRIPTION },
    ColumnComment { name: "is_active", label: crate::messages::database::columns::SUBSCRIPTION_IS_ACTIVE_LABEL, description: crate::messages::database::columns::SUBSCRIPTION_IS_ACTIVE_DESCRIPTION },
    ColumnComment { name: "subscription_id", label: crate::messages::database::columns::SUBSCRIPTION_SUBSCRIPTION_ID_LABEL, description: crate::messages::database::columns::SUBSCRIPTION_SUBSCRIPTION_ID_DESCRIPTION },
    ColumnComment { name: "description", label: crate::messages::database::columns::SUBSCRIPTION_DESCRIPTION_LABEL, description: crate::messages::database::columns::SUBSCRIPTION_DESCRIPTION_DESCRIPTION },
    ColumnComment { name: "checked_at", label: crate::messages::database::columns::SUBSCRIPTION_CHECKED_AT_LABEL, description: crate::messages::database::columns::SUBSCRIPTION_CHECKED_AT_DESCRIPTION },
];

const APPS_COLUMNS: &[ColumnComment] = &[
    ColumnComment { name: "id", label: crate::messages::database::columns::APPS_ID_LABEL, description: crate::messages::database::columns::APPS_ID_DESCRIPTION },
    ColumnComment { name: "name", label: crate::messages::database::columns::APPS_NAME_LABEL, description: crate::messages::database::columns::APPS_NAME_DESCRIPTION },
    ColumnComment { name: "description", label: crate::messages::database::columns::APPS_DESCRIPTION_LABEL, description: crate::messages::database::columns::APPS_DESCRIPTION_DESCRIPTION },
    ColumnComment { name: "path", label: crate::messages::database::columns::APPS_PATH_LABEL, description: crate::messages::database::columns::APPS_PATH_DESCRIPTION },
    ColumnComment { name: "icon", label: crate::messages::database::columns::APPS_ICON_LABEL, description: crate::messages::database::columns::APPS_ICON_DESCRIPTION },
    ColumnComment { name: "registered_at", label: crate::messages::database::columns::APPS_REGISTERED_AT_LABEL, description: crate::messages::database::columns::APPS_REGISTERED_AT_DESCRIPTION },
];

const TABLE_COMMENTS: &[TableComment] = &[
    // ── テーブル ──
    TableComment {
        name: "sessions",
        label: crate::messages::database::tables::SESSIONS_LABEL,
        description: crate::messages::database::tables::SESSIONS_DESCRIPTION,
        storage: crate::messages::database::tables::SESSIONS_STORAGE,
        columns: SESSIONS_COLUMNS,
        default_sort: Some(("start_time", "DESC")),
        is_view: false,
    },
    TableComment {
        name: "visits",
        label: crate::messages::database::tables::VISITS_LABEL,
        description: crate::messages::database::tables::VISITS_DESCRIPTION,
        storage: crate::messages::database::tables::VISITS_STORAGE,
        columns: VISITS_COLUMNS,
        default_sort: Some(("join_time", "DESC")),
        is_view: false,
    },
    TableComment {
        name: "with_users",
        label: crate::messages::database::tables::WITH_USERS_LABEL,
        description: crate::messages::database::tables::WITH_USERS_DESCRIPTION,
        storage: crate::messages::database::tables::WITH_USERS_STORAGE,
        columns: WITH_USERS_COLUMNS,
        default_sort: Some(("join_time", "DESC")),
        is_view: false,
    },
    TableComment {
        name: "find_users",
        label: crate::messages::database::tables::FIND_USERS_LABEL,
        description: crate::messages::database::tables::FIND_USERS_DESCRIPTION,
        storage: crate::messages::database::tables::FIND_USERS_STORAGE,
        columns: FIND_USERS_COLUMNS,
        default_sort: None,
        is_view: false,
    },
    TableComment {
        name: "notifications",
        label: crate::messages::database::tables::NOTIFICATIONS_LABEL,
        description: crate::messages::database::tables::NOTIFICATIONS_DESCRIPTION,
        storage: crate::messages::database::tables::NOTIFICATIONS_STORAGE,
        columns: NOTIFICATIONS_COLUMNS,
        default_sort: Some(("received_at", "DESC")),
        is_view: false,
    },
    TableComment {
        name: "screenshots",
        label: crate::messages::database::tables::SCREENSHOTS_LABEL,
        description: crate::messages::database::tables::SCREENSHOTS_DESCRIPTION,
        storage: crate::messages::database::tables::SCREENSHOTS_STORAGE,
        columns: SCREENSHOTS_COLUMNS,
        default_sort: Some(("timestamp", "DESC")),
        is_view: false,
    },
    TableComment {
        name: "osc",
        label: crate::messages::database::tables::OSC_LABEL,
        description: crate::messages::database::tables::OSC_DESCRIPTION,
        storage: crate::messages::database::tables::OSC_STORAGE,
        columns: OSC_COLUMNS,
        default_sort: Some(("timestamp", "DESC")),
        is_view: false,
    },
    TableComment {
        name: "subscription",
        label: crate::messages::database::tables::SUBSCRIPTION_LABEL,
        description: crate::messages::database::tables::SUBSCRIPTION_DESCRIPTION,
        storage: crate::messages::database::tables::SUBSCRIPTION_STORAGE,
        columns: SUBSCRIPTION_COLUMNS,
        default_sort: Some(("checked_at", "DESC")),
        is_view: false,
    },
    TableComment {
        name: "apps",
        label: crate::messages::database::tables::APPS_LABEL,
        description: crate::messages::database::tables::APPS_DESCRIPTION,
        storage: crate::messages::database::tables::APPS_STORAGE,
        columns: APPS_COLUMNS,
        default_sort: None,
        is_view: false,
    },
    // ── ビュー ──
    TableComment {
        name: "visit_summary",
        label: crate::messages::database::tables::VISIT_SUMMARY_LABEL,
        description: crate::messages::database::tables::VISIT_SUMMARY_DESCRIPTION,
        storage: crate::messages::database::tables::VISIT_SUMMARY_STORAGE,
        columns: VISIT_SUMMARY_COLUMNS,
        default_sort: Some(("join_time", "DESC")),
        is_view: true,
    },
    TableComment {
        name: "with_users_detail",
        label: crate::messages::database::tables::WITH_USERS_DETAIL_LABEL,
        description: crate::messages::database::tables::WITH_USERS_DETAIL_DESCRIPTION,
        storage: crate::messages::database::tables::WITH_USERS_DETAIL_STORAGE,
        columns: WITH_USERS_DETAIL_COLUMNS,
        default_sort: Some(("join_time", "DESC")),
        is_view: true,
    },
    TableComment {
        name: "screenshots_detail",
        label: crate::messages::database::tables::SCREENSHOTS_DETAIL_LABEL,
        description: crate::messages::database::tables::SCREENSHOTS_DETAIL_DESCRIPTION,
        storage: crate::messages::database::tables::SCREENSHOTS_DETAIL_STORAGE,
        columns: SCREENSHOTS_DETAIL_COLUMNS,
        default_sort: Some(("timestamp", "DESC")),
        is_view: true,
    },
];

/// SQL に補間する前にテーブル名を検証する。
///
/// パラメータバインドではテーブル名を動的に指定できないため、
/// ASCII 英数字と `_` のみを許可してインジェクションを防ぐ。
///
/// # 戻り値
/// ASCII 英数字と `_` のみを含む場合は元のテーブル名。
///
/// # Errors
/// それ以外の文字が含まれる場合にエラーを返し、プレビュークエリの悪用を防ぐ。
fn sanitize_table_name(table_name: &str) -> Result<&str, String> {
    if utils::is_sql_identifier(table_name) {
        Ok(table_name)
    } else {
        Err(crate::messages::commands::database::SANITIZE_TABLE_NAME_TABLE_INVALID.to_string())
    }
}

/// データベーステーブルの登録済み UI メタデータを検索する。
fn get_table_comment(table_name: &str) -> Option<&'static TableComment> {
    TABLE_COMMENTS.iter().find(|table_comment| table_comment.name == table_name)
}

/// テーブル内のcolumnの登録済み UI メタデータを検索する。
fn get_column_comment(table_name: &str, column_name: &str) -> Option<&'static ColumnComment> {
    get_table_comment(table_name).and_then(|table_comment| table_comment.columns.iter().find(|column_comment| column_comment.name == column_name))
}

/// `ORDER BY` に補間できるcolumn名か確認する。
///
/// column名は値バインドできないため、文字種だけでなく登録済みメタデータ上に
/// 存在することも確認する。IPC から未知columnを直接渡された場合は
/// SQL エラーに落とさず、明示的な入力エラーとして返す。
fn sanitize_sort_column(table_name: &str, column_name: &str) -> Result<&'static str, String> {
    if !utils::is_sql_identifier(column_name) {
        return Err(crate::messages::commands::database::SANITIZE_SORT_COLUMN_COLUMN_INVALID.to_string());
    }

    get_column_comment(table_name, column_name).map(|column_comment| column_comment.name).ok_or_else(|| crate::messages::commands::database::sanitize_sort_column_column_missing(&column_name))
}

/// ビューアに表示するテーブル・ビューを `TABLE_COMMENTS` の登録順で返す。
///
/// `TABLE_COMMENTS` に登録されたもののみ表示し、未登録のテーブル/ビューは非表示。
fn list_visible_objects(path: &Path) -> Result<Vec<String>, String> {
    let conn = rusqlite::Connection::open(path).map_err(|err| utils::command_open_err(path, err))?;
    let mut stmt = conn
        .prepare(
            "SELECT name
             FROM sqlite_master
             WHERE type IN ('table', 'view') AND name NOT LIKE 'sqlite_%'",
        )
        .map_err(|err| utils::command_err(crate::messages::commands::database::LIST_VISIBLE_OBJECTS_TABLE_PREPARE_FAILED, err))?;

    let rows = stmt.query_map([], |row| row.get::<_, String>(0)).map_err(|err| utils::command_err(crate::messages::commands::database::LIST_VISIBLE_OBJECTS_TABLE_FAILED, err))?;

    let mut db_objects: Vec<String> = Vec::new();
    for row in rows {
        match row {
            Ok(name) => db_objects.push(name),
            Err(err) => utils::log_warn(&crate::messages::commands::database::list_visible_objects_table_row_decode_failed(&err)),
        }
    }

    Ok(TABLE_COMMENTS.iter().filter(|tc| db_objects.contains(&tc.name.to_string())).map(|tc| tc.name.to_string()).collect())
}

/// 開かれた `SQLite` 接続内に指定名のテーブルまたはビューが存在するか確認する。
fn object_exists(conn: &rusqlite::Connection, name: &str) -> Result<bool, String> {
    let exists = conn
        .query_row(
            "SELECT EXISTS(
                SELECT 1
                FROM sqlite_master
                WHERE type IN ('table', 'view') AND name = ?1
            )",
            [name],
            |row| row.get::<_, i64>(0),
        )
        .map_err(|err| utils::command_err(crate::messages::commands::database::OBJECT_EXISTS_TABLE_VERIFY_FAILED, err))?;

    Ok(exists == 1)
}

/// 要求されたプレビューテーブルを所有するデータベースを開く。
fn open_preview_database(table_name: &str) -> Result<(rusqlite::Connection, String), String> {
    if get_table_comment(table_name).is_none() {
        return Err(crate::messages::commands::database::open_preview_database_registration_table_text(&table_name));
    }

    let db_path = get_db_path()?;
    if db_path.exists() {
        let conn = rusqlite::Connection::open(&db_path).map_err(|err| utils::command_open_err(&db_path, err))?;
        if object_exists(&conn, table_name)? {
            return Ok((conn, "Main DB".to_string()));
        }
    }

    Err(crate::messages::commands::database::open_preview_database_table_missing(&table_name))
}

/// 読み取り専用プレビュー可能な DB テーブルを一覧取得する。
///
/// # Errors
/// データベースを列挙できない場合にエラーを返す。
#[tauri::command]
pub fn get_db_tables() -> Result<Vec<DbTableSummary>, String> {
    let db_path = get_db_path()?;
    let visible = if db_path.exists() { list_visible_objects(&db_path)? } else { Vec::new() };

    Ok(visible
        .into_iter()
        .map(|name| {
            let comment = get_table_comment(&name);
            DbTableSummary {
                label: comment.map_or_else(|| name.clone(), |value| value.label.to_string()),
                description: comment.map_or_else(|| crate::messages::commands::database::GET_DB_TABLES_TABLE_REGISTRATION_TEXT.to_string(), |value| value.description.to_string()),
                storage: comment.map_or_else(|| "DB".to_string(), |value| value.storage.to_string()),
                is_view: comment.is_some_and(|value| value.is_view),
                name,
            }
        })
        .collect())
}

/// DB プレビューで1ページあたりに返す最大行数。
/// Frontend側の `pageSize` と一致させる。
const PAGE_SIZE: u32 = 500;

/// 選択された DB テーブルのページネーション付きプレビュー行とcolumnメタデータを読み取る。
///
/// 並び順は `sort_column` / `sort_dir` 引数が優先され、未指定時は
/// `TABLE_COMMENTS` の `default_sort` にフォールバックする。1ページあたり
/// 最大 `PAGE_SIZE` 行を返す。
///
/// # Errors
/// テーブル名が不正、またはプレビュークエリに失敗した場合にエラーを返す。
#[tauri::command]
pub fn get_db_table_data(table_name: &str, page: Option<u32>, sort_column: Option<String>, sort_dir: Option<String>) -> Result<TableData, String> {
    let table_name = sanitize_table_name(table_name)?;
    let (conn, storage_label) = open_preview_database(table_name)?;
    fetch_table_data(&conn, table_name, &storage_label, page, sort_column, sort_dir)
}

/// 開かれた接続から1テーブルのページネーション付きデータを取得する。
///
/// 接続を引数で受け取ることで、registryや実 DB ファイルを経由せず
/// インメモリ DB に対してカウント・ソート・ページング・セル整形ロジックを検証できる。
fn fetch_table_data(conn: &rusqlite::Connection, table_name: &str, storage_label: &str, page: Option<u32>, sort_column: Option<String>, sort_dir: Option<String>) -> Result<TableData, String> {
    let total_rows: u32 = conn.query_row(&format!("SELECT COUNT(*) FROM {table_name}"), [], |row| row.get(0)).map_err(|err| utils::command_err(crate::messages::commands::database::FETCH_TABLE_DATA_FAILED, err))?;

    let offset = page.unwrap_or(0).saturating_mul(PAGE_SIZE);
    let order_clause = match sort_column {
        Some(ref col) => {
            let col = sanitize_sort_column(table_name, col)?;
            let dir = match sort_dir.as_deref() {
                Some("asc") => "ASC",
                _ => "DESC",
            };
            format!("ORDER BY {col} {dir}")
        }
        _ => get_table_comment(table_name).and_then(|tc| tc.default_sort).map_or_else(String::new, |(col, dir)| format!("ORDER BY {col} {dir}")),
    };
    let sql = format!("SELECT * FROM {table_name} {order_clause} LIMIT {PAGE_SIZE} OFFSET {offset}");
    let mut stmt = conn.prepare(&sql).map_err(|err| utils::command_err(&crate::messages::commands::database::fetch_table_data_prepare_failed(&sql), err))?;

    let column_count = stmt.column_count();
    let columns = stmt
        .column_names()
        .iter()
        .map(|name| {
            let comment = get_column_comment(table_name, name);
            DbColumnMeta {
                name: (*name).to_string(),
                label: comment.map_or_else(|| (*name).to_string(), |value| value.label.to_string()),
                description: comment.map_or_else(|| crate::messages::commands::database::FETCH_TABLE_DATA_COLUMN_REGISTRATION_TEXT.to_string(), |value| value.description.to_string()),
            }
        })
        .collect::<Vec<_>>();

    let mut rows = stmt.query([]).map_err(|err| utils::command_err(crate::messages::commands::database::FETCH_TABLE_DATA_TABLE_FAILED, err))?;
    let mut result_rows = Vec::new();

    while let Some(row) = rows.next().map_err(|err| utils::command_err(crate::messages::commands::database::FETCH_TABLE_DATA_TABLE_READ_FAILED, err))? {
        let mut values = Vec::with_capacity(column_count);
        for index in 0..column_count {
            let value: rusqlite::types::Value = row.get(index).map_err(|err| utils::command_err(crate::messages::commands::database::FETCH_TABLE_DATA_TABLE_CELL_DECODE_FAILED, err))?;
            values.push(match value {
                rusqlite::types::Value::Null => "NULL".to_string(),
                rusqlite::types::Value::Integer(number) => number.to_string(),
                rusqlite::types::Value::Real(number) => number.to_string(),
                rusqlite::types::Value::Text(text) => text,
                rusqlite::types::Value::Blob(_) => "<BLOB>".to_string(),
            });
        }
        result_rows.push(values);
    }

    let table_comment = get_table_comment(table_name);
    Ok(TableData {
        name: table_name.to_string(),
        label: table_comment.map_or_else(|| table_name.to_string(), |value| value.label.to_string()),
        description: table_comment.map_or_else(|| crate::messages::commands::database::FETCH_TABLE_DATA_TABLE_REGISTRATION_TEXT.to_string(), |value| value.description.to_string()),
        storage: table_comment.map_or_else(|| storage_label.to_string(), |value| value.storage.to_string()),
        columns,
        rows: result_rows,
        total_rows,
    })
}

#[cfg(test)]
include!("database_tests.rs");
