import { storageKeys } from '../../../shared/constants';

/** アプリがサポートするテーマの切替順 */
export const themeModes = ['light', 'dark'] as const;

export type ThemeMode = (typeof themeModes)[number];

function isThemeMode(value: string | null): value is ThemeMode {
  return themeModes.some((theme) => theme === value);
}

/** ブラウザストレージから初期テーマを読み込む（未設定・アクセス不可時はlight） */
export function readInitialTheme(): ThemeMode {
  if (typeof window === 'undefined') {
    return 'light';
  }
  try {
    const stored = window.localStorage.getItem(storageKeys.THEME);
    return isThemeMode(stored) ? stored : 'light';
  } catch {
    return 'light';
  }
}

/** 現在のテーマをブラウザストレージに保存する */
export function saveTheme(themeMode: ThemeMode) {
  if (typeof window === 'undefined') {
    return;
  }
  try {
    window.localStorage.setItem(storageKeys.THEME, themeMode);
  } catch {
    // ストレージ無効・容量超過時はメモリ上のテーマ状態を維持する
  }
}
