use std::path::Path;
use std::process::Command;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

use winreg::enums::HKEY_CURRENT_USER;
use winreg::RegKey;

use crate::utils;

/// 予期しない異常終了をログファイルに記録するパニックフックを設定する。
///
/// `StellaRecord` はコンソールなしで動作し得るため、Frontendが
/// パニック詳細を表示できなくても障害を診断可能にする。
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        let location = match info.location() {
            Some(location) => format!("{}:{}", location.file(), location.line()),
            None => crate::messages::platform::INSTALL_PANIC_HOOK_FAILED.to_string(),
        };
        let payload = info.payload();
        let message = if let Some(text) = payload.downcast_ref::<&str>() {
            text.to_string()
        } else if let Some(text) = payload.downcast_ref::<String>() {
            text.clone()
        } else {
            crate::messages::platform::INSTALL_PANIC_HOOK_READ_FAILED.to_string()
        };

        utils::log_err(&format!("[PANIC] {message} ({location})"));
    }));
}

/// `StellaRecord` の多重起動を防止する。
///
/// 共有データベースとバックグラウンド処理を所有するため、単一インスタンス実行で
/// 重複書き込みや UI 状態の不整合を回避する。
///
/// # 戻り値
/// なし。別のインスタンスが既に起動中の場合はプロセスを即終了する。
pub fn ensure_single_instance() {
    #[cfg(windows)]
    {
        use std::mem::ManuallyDrop;

        use windows::core::PCWSTR;
        use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
        use windows::Win32::System::Threading::CreateMutexW;

        let name = "Local\\StellaRecord_SingleInstance".to_string();
        // test専用processでは利用者の通常起動と競合しないkernel object名だけを使用する。
        #[cfg(test)]
        let name = single_instance_fixture_name(name);
        let mutex_name = utils::to_wide(&name);
        let mutex = match unsafe { CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr())) } {
            Ok(mutex) => mutex,
            Err(err) => {
                utils::log_warn(&crate::messages::platform::ensure_single_instance_failed(&err));
                return;
            }
        };
        if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
            std::process::exit(0);
        }
        // プロセス終了までハンドルを保持し、他インスタンスが検出できるようにする。
        let _ = ManuallyDrop::new(mutex);
    }
}

#[cfg(test)]
fn single_instance_fixture_name(default: String) -> String {
    std::env::var("STELLA_SINGLE_INSTANCE_FIXTURE_NAME").map_or(default, |value| {
        assert!(value.starts_with("Local\\StellaRecord.Tests."));
        value
    })
}

/// Windows でコンソールウィンドウを表示せずに外部プロセスを起動する。
///
/// # Errors
/// 対象の実行ファイルを起動できない場合にエラーを返す。
pub fn launch_external_process(path: &str) -> Result<(), String> {
    let mut cmd = Command::new(path);
    // CREATE_NO_WINDOW (0x0800_0000) により、非コンソールプロセスから
    // GUI アプリを起動する際のコンソール表示を抑制する。
    #[cfg(windows)]
    cmd.creation_flags(0x0800_0000);

    cmd.spawn().map_err(|err| utils::command_err(&crate::messages::platform::launch_external_process_failed(&path), err))?;
    Ok(())
}

/// COM STA を RAII で管理し、早期 return や panic 時も必ず `CoUninitialize` を呼ぶ。
#[cfg(windows)]
struct ComStaGuard;

#[cfg(windows)]
impl Drop for ComStaGuard {
    fn drop(&mut self) {
        unsafe {
            windows::Win32::System::Com::CoUninitialize();
        }
    }
}

/// 現在のスレッドを COM STA として初期化する。
#[cfg(windows)]
fn init_com_sta() -> Result<ComStaGuard, windows::core::HRESULT> {
    use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};

    let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    if hr.is_err() {
        Err(hr)
    } else {
        Ok(ComStaGuard)
    }
}

/// `IFileOpenDialog::Show` を実行し、キャンセル (`Ok(false)`) と実エラー (`Err`) を区別する。
#[cfg(windows)]
fn show_file_open_dialog(dialog: &windows::Win32::UI::Shell::IFileOpenDialog, owner: windows::Win32::Foundation::HWND, err_context: &str) -> Result<bool, String> {
    use windows::core::HRESULT;
    use windows::Win32::Foundation::ERROR_CANCELLED;

    match unsafe { dialog.Show(owner) } {
        Ok(()) => Ok(true),
        Err(err) if err.code() == HRESULT::from_win32(ERROR_CANCELLED.0) => Ok(false),
        Err(err) => Err(utils::command_err(err_context, err)),
    }
}

/// `IShellItem` からfilesystemパス文字列を取り出し、COM 確保メモリを必ず解放する。
#[cfg(windows)]
fn shell_item_to_path<F>(item: &windows::Win32::UI::Shell::IShellItem, map_err: F) -> Result<String, String>
where
    F: FnOnce(windows::core::Error) -> String,
{
    use std::os::windows::ffi::OsStringExt;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::SIGDN_FILESYSPATH;

    let display_name = unsafe { item.GetDisplayName(SIGDN_FILESYSPATH) }.map_err(map_err)?;
    let path = unsafe {
        let len = (0..).take_while(|&i| *display_name.0.add(i) != 0).count();
        let slice = std::slice::from_raw_parts(display_name.0, len);
        std::ffi::OsString::from_wide(slice).to_string_lossy().into_owned()
    };
    unsafe { CoTaskMemFree(Some(display_name.0.cast())) };
    Ok(path)
}

/// 実行ファイルの親フォルダを開き、そのファイルをエクスプローラーで選択する。
///
/// # Errors
/// 対象ファイル、COM 初期化、または Shell 操作に失敗した場合にエラーを返す。
pub fn show_file_in_folder(path: &Path) -> Result<(), String> {
    use windows::core::PCWSTR;
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{SHOpenFolderAndSelectItems, SHParseDisplayName};

    if !path.is_file() {
        return Err(crate::messages::platform::SHOW_FILE_IN_FOLDER_FILE_MISSING.to_string());
    }
    let _com = init_com_sta().map_err(|hr| utils::command_err(crate::messages::platform::SHOW_FILE_IN_FOLDER_INITIALIZE_FAILED, hr))?;

    let wide = utils::to_wide(path);
    let mut item_id_list = std::ptr::null_mut();
    unsafe { SHParseDisplayName(PCWSTR(wide.as_ptr()), None, &raw mut item_id_list, 0, None) }.map_err(|err| utils::command_err(crate::messages::platform::SHOW_FILE_IN_FOLDER_RESOLVE_FAILED, err))?;
    // 選択配列を省略すると、絶対 PIDL が示すファイルを親フォルダ内で選択する。
    let result = unsafe { SHOpenFolderAndSelectItems(item_id_list, None, 0) }.map_err(|err| utils::command_err(crate::messages::platform::SHOW_FILE_IN_FOLDER_OPEN_FAILED, err));
    unsafe { CoTaskMemFree(Some(item_id_list.cast())) };
    result
}

/// Windows スタートアップ一覧への登録・解除を行う。
///
/// # Errors
/// スタートアップのregistryキーを更新できない場合にエラーを返す。
pub fn set_startup_enabled(value_name: &str, enabled: bool) -> Result<(), String> {
    let run_key = RegKey::predef(HKEY_CURRENT_USER).create_subkey("Software\\Microsoft\\Windows\\CurrentVersion\\Run").map_err(|err| utils::command_err(crate::messages::platform::SET_STARTUP_ENABLED_OPEN_FAILED, err))?.0;

    // 登録時のみ自身の実行ファイルパスを解決する（解除時は不要）。
    let command = if enabled {
        let executable = std::env::current_exe().map_err(|err| utils::command_err(crate::messages::platform::SET_STARTUP_ENABLED_FILE_PATH_READ_FAILED, err))?;
        Some(format!("\"{}\"", executable.display()))
    } else {
        None
    };

    apply_startup_value(&run_key, value_name, command.as_deref())
}

/// Run キーに対するスタートアップ値の登録／解除を適用する。
///
/// Run キーと登録コマンドを引数で受け取ることで、実際の起動キーに触れず
/// テスト専用キーで登録・解除・「値なし解除」の各分岐を検証できる。
/// `command` が `Some` なら登録、`None` なら解除。解除時に値が存在しない場合は
/// 正常終了として扱う（冪等な解除）。
fn apply_startup_value(run_key: &RegKey, value_name: &str, command: Option<&str>) -> Result<(), String> {
    if let Some(command) = command {
        run_key.set_value(value_name, &command.to_string()).map_err(|err| utils::command_err(crate::messages::platform::APPLY_STARTUP_VALUE_REGISTRATION_FAILED, err))?;
    } else if let Err(err) = run_key.delete_value(value_name) {
        if err.kind() != std::io::ErrorKind::NotFound {
            return Err(utils::command_err(crate::messages::platform::APPLY_STARTUP_VALUE_FAILED, err));
        }
    }

    Ok(())
}

/// exe ファイルからアイコンを抽出し、PNG バイト列として返す。
///
/// シェルの Jumbo イメージリスト (256×256) から高解像度アイコンの取得を試み、
/// 失敗した場合は `ExtractIconExW` (32×32) にフォールバックする。
pub fn extract_exe_icon_png(exe_path: &Path) -> Option<Vec<u8>> {
    extract_icon_jumbo(exe_path).or_else(|| extract_icon_fallback(exe_path))
}

/// `SHGetImageList(SHIL_JUMBO)` 経由で 256×256 アイコンを取得する。
fn extract_icon_jumbo(exe_path: &Path) -> Option<Vec<u8>> {
    use windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES;
    use windows::Win32::UI::Controls::IImageList;
    use windows::Win32::UI::Shell::{SHGetFileInfoW, SHGetImageList, SHFILEINFOW, SHGFI_SYSICONINDEX};
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};

    const SHIL_JUMBO: i32 = 4;

    let wide_path = utils::to_wide(exe_path.as_os_str());
    let _com = init_com_sta().ok();

    let mut file_info = SHFILEINFOW::default();
    #[allow(clippy::cast_possible_truncation)]
    let ret = unsafe { SHGetFileInfoW(windows::core::PCWSTR(wide_path.as_ptr()), FILE_FLAGS_AND_ATTRIBUTES::default(), Some(&raw mut file_info), std::mem::size_of::<SHFILEINFOW>() as u32, SHGFI_SYSICONINDEX) };
    if ret == 0 {
        return None;
    }

    let image_list: IImageList = unsafe { SHGetImageList(SHIL_JUMBO) }.ok()?;

    let hicon: HICON = unsafe { image_list.GetIcon(file_info.iIcon, 1) }.ok()?;
    let png = hicon_to_png(hicon);
    unsafe {
        let _ = DestroyIcon(hicon);
    }
    png
}

/// `ExtractIconExW` による 32×32 フォールバック。
fn extract_icon_fallback(exe_path: &Path) -> Option<Vec<u8>> {
    use windows::Win32::UI::Shell::ExtractIconExW;
    use windows::Win32::UI::WindowsAndMessaging::{DestroyIcon, HICON};

    let wide_path = utils::to_wide(exe_path.as_os_str());

    let mut large_icon = HICON::default();
    let count = unsafe { ExtractIconExW(windows::core::PCWSTR(wide_path.as_ptr()), 0, Some(&raw mut large_icon), None, 1) };
    if count == 0 || large_icon.is_invalid() {
        return None;
    }

    let result = hicon_to_png(large_icon);
    unsafe {
        let _ = DestroyIcon(large_icon);
    }
    result
}

/// HICON → PNG バイト列変換。
fn hicon_to_png(hicon: windows::Win32::UI::WindowsAndMessaging::HICON) -> Option<Vec<u8>> {
    use std::io::Cursor;

    use image::{ImageFormat, RgbaImage};
    use windows::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, DeleteObject, GetDIBits, GetObjectW, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, RGBQUAD};
    use windows::Win32::UI::WindowsAndMessaging::GetIconInfo;

    let mut icon_info = windows::Win32::UI::WindowsAndMessaging::ICONINFO::default();
    unsafe { GetIconInfo(hicon, &raw mut icon_info) }.ok()?;

    let color_bmp = icon_info.hbmColor;
    let mask_bmp = icon_info.hbmMask;

    let cleanup_bitmaps = || unsafe {
        let _ = DeleteObject(color_bmp);
        let _ = DeleteObject(mask_bmp);
    };

    let mut bmp = BITMAP::default();
    #[allow(clippy::cast_possible_truncation, clippy::cast_possible_wrap)]
    let bmp_size = std::mem::size_of::<BITMAP>() as i32;
    if unsafe { GetObjectW(color_bmp, bmp_size, Some((&raw mut bmp).cast())) } == 0 {
        cleanup_bitmaps();
        return None;
    }

    let width = bmp.bmWidth;
    let height = bmp.bmHeight;
    let (Ok(w), Ok(h)) = (u32::try_from(width), u32::try_from(height)) else {
        cleanup_bitmaps();
        return None;
    };
    let Some(pixel_bytes) = (w > 0 && h > 0).then(|| usize::try_from(w).ok()?.checked_mul(usize::try_from(h).ok()?)?.checked_mul(4)).flatten() else {
        cleanup_bitmaps();
        return None;
    };

    #[allow(clippy::cast_possible_truncation)]
    let mut bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // 負値で top-down (上から下へ並ぶ DIB)
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        bmiColors: [RGBQUAD::default()],
    };

    let mut pixels = vec![0u8; pixel_bytes];
    let hdc = unsafe { CreateCompatibleDC(None) };

    let scan_result = unsafe { GetDIBits(hdc, color_bmp, 0, h, Some(pixels.as_mut_ptr().cast()), &raw mut bmi, DIB_RGB_COLORS) };

    let _ = unsafe { DeleteDC(hdc) };
    cleanup_bitmaps();

    if scan_result == 0 {
        return None;
    }

    // BGRA → RGBA
    for chunk in pixels.chunks_exact_mut(4) {
        chunk.swap(0, 2);
    }

    let img = RgbaImage::from_raw(w, h, pixels)?;
    let mut buf = Cursor::new(Vec::new());
    img.write_to(&mut buf, ImageFormat::Png).ok()?;
    Some(buf.into_inner())
}

/// exe の Windows `VersionInfo` から表示名を抽出する。
///
/// `FileDescription` を優先し、空または取得できない場合は `ProductName` にフォールバックし、
/// それも取得できない場合は拡張子を除いたファイル名を返す。完全に解決できない場合は `None`。
#[cfg(windows)]
pub fn read_exe_display_name(exe_path: &Path) -> Option<String> {
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};

    let wide_path = utils::to_wide(exe_path.as_os_str());

    let file_stem_fallback = exe_path.file_stem().map(|stem| stem.to_string_lossy().into_owned());

    let size = unsafe { GetFileVersionInfoSizeW(PCWSTR(wide_path.as_ptr()), None) };
    if size == 0 {
        return file_stem_fallback;
    }

    let mut buffer = vec![0u8; size as usize];
    if unsafe { GetFileVersionInfoW(PCWSTR(wide_path.as_ptr()), 0, size, buffer.as_mut_ptr().cast()) }.is_err() {
        return file_stem_fallback;
    }

    // 利用可能な翻訳一覧を取得し、最初の言語/コードページ組を採用する。
    let mut translations_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
    let mut translations_len: u32 = 0;
    let translation_subblock = utils::to_wide("\\VarFileInfo\\Translation");
    let translations_ok = unsafe { VerQueryValueW(buffer.as_ptr().cast(), PCWSTR(translation_subblock.as_ptr()), &raw mut translations_ptr, &raw mut translations_len) };

    let mut candidate_paths: Vec<(u16, u16)> = Vec::new();
    if translations_ok.as_bool() && !translations_ptr.is_null() && translations_len >= 4 {
        let count = (translations_len as usize) / 4;
        let pairs = unsafe { std::slice::from_raw_parts(translations_ptr.cast::<u16>(), count * 2) };
        for chunk in pairs.chunks_exact(2) {
            candidate_paths.push((chunk[0], chunk[1]));
        }
    }
    // 英語 (US) / Unicode のフォールバックも試す。
    candidate_paths.push((0x0409, 0x04B0));
    candidate_paths.push((0x0000, 0x04B0));

    let lookup_string = |lang: u16, codepage: u16, field: &str| -> Option<String> {
        let subblock = format!("\\StringFileInfo\\{lang:04x}{codepage:04x}\\{field}");
        let wide = utils::to_wide(subblock);
        let mut value_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
        let mut value_len: u32 = 0;
        let result = unsafe { VerQueryValueW(buffer.as_ptr().cast(), PCWSTR(wide.as_ptr()), &raw mut value_ptr, &raw mut value_len) };
        if !result.as_bool() || value_ptr.is_null() || value_len == 0 {
            return None;
        }
        let slice = unsafe { std::slice::from_raw_parts(value_ptr.cast::<u16>(), value_len as usize) };
        // 末尾の NUL を除去
        let trimmed = match slice.iter().position(|c| *c == 0) {
            Some(pos) => &slice[..pos],
            None => slice,
        };
        let text = String::from_utf16_lossy(trimmed);
        let trimmed_text = text.trim();
        if trimmed_text.is_empty() {
            None
        } else {
            Some(trimmed_text.to_string())
        }
    };

    for field in ["FileDescription", "ProductName"] {
        for (lang, codepage) in &candidate_paths {
            if let Some(value) = lookup_string(*lang, *codepage, field) {
                return Some(value);
            }
        }
    }

    file_stem_fallback
}

#[cfg(not(windows))]
pub fn read_exe_display_name(exe_path: &Path) -> Option<String> {
    exe_path.file_stem().map(|stem| stem.to_string_lossy().into_owned())
}

/// ネイティブファイルダイアログで exe ファイルを選択する。
///
/// # Errors
/// COM 初期化やダイアログ生成に失敗した場合にエラーを返す。
pub fn pick_exe_file_dialog() -> Result<Option<String>, String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_FILEMUSTEXIST, FOS_PATHMUSTEXIST};

    let owner = unsafe { GetActiveWindow() };
    let _com = init_com_sta().map_err(|hr| crate::messages::platform::pick_exe_file_dialog_failed(&hr))?;

    let dialog: IFileOpenDialog = unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.map_err(|e| crate::messages::platform::pick_exe_file_dialog_file_log_create_failed(&e))?;

    let filter_name = HSTRING::from(crate::messages::platform::PICK_EXE_FILE_DIALOG_FILE_TEXT);
    let filter_spec = HSTRING::from("*.exe");
    let filters = [COMDLG_FILTERSPEC { pszName: PCWSTR(filter_name.as_ptr()), pszSpec: PCWSTR(filter_spec.as_ptr()) }];

    unsafe {
        dialog.SetFileTypes(&filters).map_err(|e| crate::messages::platform::pick_exe_file_dialog_settings_failed(&e))?;
        dialog.SetOptions(FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST).map_err(|e| crate::messages::platform::pick_exe_file_dialog_dialog_options_failed(&e))?;
    }

    if !show_file_open_dialog(&dialog, owner, crate::messages::platform::PICK_EXE_FILE_DIALOG_SHOW_FAILED)? {
        return Ok(None);
    }

    let item = unsafe { dialog.GetResult() }.map_err(|e| crate::messages::platform::pick_exe_file_dialog_result_read_failed(&e))?;
    let path = shell_item_to_path(&item, |e| crate::messages::platform::pick_exe_file_dialog_file_path_read_failed(&e))?;
    Ok(Some(path))
}

/// ログ読込元を選択する。実在するfilesystemフォルダだけを受け入れる。
/// UI スレッドから呼び出し、アクティブなアプリ画面を所有者にする。
///
/// # Errors
/// COM 初期化、ダイアログ操作、または選択結果の取得に失敗した場合にエラーを返す。
pub fn pick_log_source_directory_dialog(current: Option<&Path>) -> Result<Option<String>, String> {
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
    use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
    use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, IShellItem, SHCreateItemFromParsingName, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS};

    let owner = unsafe { GetActiveWindow() };
    let _com = init_com_sta().map_err(|hr| crate::messages::platform::pick_log_source_directory_dialog_initialize_failed(&hr))?;

    let dialog: IFileOpenDialog = unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.map_err(|err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_CREATE_FAILED, err))?;
    unsafe {
        let options = dialog.GetOptions().map_err(|err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_OPTIONS_FAILED, err))?;
        dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST).map_err(|err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_OPTIONS_FAILED, err))?;
        dialog.SetTitle(&HSTRING::from(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_TITLE)).map_err(|err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_OPTIONS_FAILED, err))?;
        if let Some(current) = current.filter(|path| path.is_dir()) {
            let wide = utils::to_wide(current);
            let folder: IShellItem = SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None).map_err(|err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_FOLDER_FAILED, err))?;
            dialog.SetFolder(&folder).map_err(|err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_FOLDER_FAILED, err))?;
        }
    }
    // 所有者を指定し、選択中の前面表示とメイン画面の操作抑止を Windows に委ねる。
    if !show_file_open_dialog(&dialog, owner, crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_SHOW_FAILED)? {
        return Ok(None);
    }
    let item = unsafe { dialog.GetResult() }.map_err(|err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_RESULT_FAILED, err))?;
    let path = shell_item_to_path(&item, |err| utils::command_err(crate::messages::platform::PICK_LOG_SOURCE_DIRECTORY_DIALOG_RESULT_FAILED, err))?;
    Ok(Some(path))
}

/// ネイティブファイル選択ダイアログでログファイルを複数選択する。
///
/// # Errors
/// COM 初期化やダイアログ生成に失敗した場合にエラーを返す。
pub fn pick_log_files_dialog() -> Result<Vec<String>, String> {
    #[cfg(windows)]
    {
        use windows::core::{HSTRING, PCWSTR};
        use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER};
        use windows::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
        use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
        use windows::Win32::UI::Shell::{FileOpenDialog, IFileOpenDialog, FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_PATHMUSTEXIST};

        let owner = unsafe { GetActiveWindow() };
        let _com = init_com_sta().map_err(|hr| crate::messages::platform::pick_log_files_dialog_failed(&hr))?;

        let dialog: IFileOpenDialog = unsafe { CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER) }.map_err(|e| crate::messages::platform::pick_log_files_dialog_file_log_create_failed(&e))?;

        let filter_name = HSTRING::from(crate::messages::platform::PICK_LOG_FILES_DIALOG_LOG_TAR_ZSTD_TEXT);
        let filter_spec = HSTRING::from("output_log_*.txt;output_log_*.tar.zst");
        let all_name = HSTRING::from(crate::messages::platform::PICK_LOG_FILES_DIALOG_FILE_TEXT);
        let all_spec = HSTRING::from("*.*");
        let filters = [COMDLG_FILTERSPEC { pszName: PCWSTR(filter_name.as_ptr()), pszSpec: PCWSTR(filter_spec.as_ptr()) }, COMDLG_FILTERSPEC { pszName: PCWSTR(all_name.as_ptr()), pszSpec: PCWSTR(all_spec.as_ptr()) }];

        unsafe {
            dialog.SetFileTypes(&filters).map_err(|e| crate::messages::platform::pick_log_files_dialog_settings_failed(&e))?;
            dialog.SetOptions(FOS_ALLOWMULTISELECT | FOS_FILEMUSTEXIST | FOS_PATHMUSTEXIST).map_err(|e| crate::messages::platform::pick_log_files_dialog_dialog_options_failed(&e))?;
        }

        if !show_file_open_dialog(&dialog, owner, crate::messages::platform::PICK_LOG_FILES_DIALOG_SHOW_FAILED)? {
            return Ok(Vec::new());
        }

        let results = unsafe { dialog.GetResults() }.map_err(|e| crate::messages::platform::pick_log_files_dialog_result_read_failed(&e))?;
        let count = unsafe { results.GetCount() }.map_err(|e| crate::messages::platform::pick_log_files_dialog_read_failed(&e))?;

        let mut paths = Vec::with_capacity(count as usize);
        for i in 0..count {
            let item = unsafe { results.GetItemAt(i) }.map_err(|e| crate::messages::platform::pick_log_files_dialog_selected_item_read_failed(&e))?;
            let path = shell_item_to_path(&item, |e| crate::messages::platform::pick_log_files_dialog_file_path_read_failed(&e))?;
            paths.push(path);
        }

        Ok(paths)
    }

    #[cfg(not(windows))]
    {
        Err(crate::messages::platform::PICK_LOG_FILES_DIALOG_FILE_LOG_FAILED.to_string())
    }
}

#[cfg(test)]
include!("platform_tests.rs");
