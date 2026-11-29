// @vitest-environment jsdom

import { act, cleanup, fireEvent, render, screen } from '@testing-library/react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { messages } from '../../../messages/ja';
import { SettingsControls } from './SettingsControls';
import { DataLocationList } from './DataLocationList';

beforeEach(() => { HTMLElement.prototype.scrollIntoView = vi.fn(); });
afterEach(cleanup);

function settingsProps() {
  return { themeMode: 'dark' as const, archiveLimitDraft: '300', isStartupEnabledDraft: false, isStartupImportEnabled: true, isStartupImportLoading: false, isStartupImportUnavailable: false, sourceLogPath: 'C:/Polaris/Data/archive', logArchivePath: 'C:/Data/logs', databasePath: 'C:/Data/events.db', isDataLocationLoading: false, isSourceLogChangeDisabled: false, onChangeSourceLogDirectory: vi.fn(), onThemeModeChange: vi.fn(), onArchiveLimitDraftChange: vi.fn(), onSaveArchiveLimit: vi.fn(), onToggleStartup: vi.fn(), onToggleStartupImport: vi.fn() };
}

describe('設定画面の操作', () => {
  it('テーマ・startup・取り込み許可を別のcallbackへ渡す', () => {
    const props = settingsProps();
    render(<SettingsControls {...props} />);
    fireEvent.click(screen.getByRole('combobox', { name: messages.SettingsControls.theme }));
    fireEvent.click(screen.getByRole('option', { name: messages.SettingsControls.lightTheme }));
    expect(props.onThemeModeChange).toHaveBeenCalledWith('light');
    fireEvent.click(screen.getByRole('checkbox', { name: messages.SettingsControls.startup }));
    expect(props.onToggleStartup).toHaveBeenCalledOnce();
    expect(screen.getByText(messages.SettingsControls.startupImportDescription)).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: messages.SettingsControls.revokeImportConsent }));
    expect(props.onToggleStartupImport).toHaveBeenCalledOnce();
    expect(screen.getByText('C:/Data/events.db')).toBeTruthy();
    expect(screen.getByText('C:/Data/logs')).toBeTruthy();
  });

  it('容量入力を8文字まで受け付け、Enterと保存ボタンで保存を要求する', () => {
    const props = settingsProps();
    render(<SettingsControls {...props} />);
    const input = screen.getByRole('spinbutton', { name: messages.SettingsControls.capacityWarning });
    fireEvent.change(input, { target: { value: '10485760' } });
    expect(props.onArchiveLimitDraftChange).toHaveBeenLastCalledWith('10485760');
    fireEvent.change(input, { target: { value: '123456789' } });
    expect(props.onArchiveLimitDraftChange).toHaveBeenCalledOnce();
    fireEvent.keyDown(input, { key: 'ArrowUp' });
    expect(props.onSaveArchiveLimit).not.toHaveBeenCalled();
    fireEvent.keyDown(input, { key: 'Enter' });
    fireEvent.click(screen.getByRole('button', { name: messages.common.save }));
    expect(props.onSaveArchiveLimit).toHaveBeenCalledTimes(2);
  });

  it('取り込み設定の取得中・取得失敗・未許可・許可済みを区別して操作可否を制御する', () => {
    const props = settingsProps();
    const { rerender } = render(<SettingsControls {...props} isStartupImportLoading />);
    const loadingButton = screen.getByRole<HTMLButtonElement>('button', { name: messages.SettingsControls.revokeImportConsent });
    expect(loadingButton.disabled).toBe(true);
    expect(screen.getByText(messages.common.loading)).toBeTruthy();
    act(() => { loadingButton.click(); });
    expect(props.onToggleStartupImport).not.toHaveBeenCalled();

    rerender(<SettingsControls {...props} isStartupImportEnabled={false} isStartupImportLoading={false} isStartupImportUnavailable />);
    const unavailableButton = screen.getByRole<HTMLButtonElement>('button', { name: messages.SettingsControls.reviewImportConsent });
    expect(unavailableButton.disabled).toBe(true);
    expect(screen.getByText(messages.SettingsControls.startupImportUnavailable)).toBeTruthy();
    expect(screen.queryByText(messages.common.loading)).toBeNull();
    act(() => { unavailableButton.click(); });
    expect(props.onToggleStartupImport).not.toHaveBeenCalled();

    rerender(<SettingsControls {...props} isStartupEnabledDraft isStartupImportEnabled={false} />);
    expect(screen.getByRole<HTMLInputElement>('checkbox', { name: messages.SettingsControls.startup }).checked).toBe(true);
    expect(screen.getByText(messages.SettingsControls.startupImportNotAllowed)).toBeTruthy();
    const allowButton = screen.getByRole<HTMLButtonElement>('button', { name: messages.SettingsControls.reviewImportConsent });
    expect(allowButton.disabled).toBe(false);
    fireEvent.click(allowButton);
    expect(props.onToggleStartupImport).toHaveBeenCalledOnce();
  });

  it('保存先の取得中と取得失敗を区別し、取得後は元のpathを保持する', () => {
    const { rerender } = render(<DataLocationList sourceLogPath="" logArchivePath="" databasePath="" isLoading />);
    expect(screen.getAllByText(messages.common.loading)).toHaveLength(3);
    rerender(<DataLocationList sourceLogPath="" logArchivePath="" databasePath="C:/Data/events.db" />);
    expect(screen.getByText(messages.DataLocations.unavailable)).toBeTruthy();
    expect(screen.getByText(messages.DataLocations.sourceUnavailable)).toBeTruthy();
    expect(screen.getByText('C:/Data/events.db').getAttribute('title')).toBe('C:/Data/events.db');
  });

  it('読込元の変更を専用callbackへ渡し、選択・保存中は変更ボタンを無効にする', () => {
    const props = settingsProps();
    const { rerender } = render(<SettingsControls {...props} />);
    expect(screen.getByText(props.sourceLogPath)).toBeTruthy();
    fireEvent.click(screen.getByRole('button', { name: messages.DataLocations.changeSourceLogDirectory }));
    expect(props.onChangeSourceLogDirectory).toHaveBeenCalledOnce();
    expect(props.onToggleStartupImport).not.toHaveBeenCalled();
    rerender(<SettingsControls {...props} isSourceLogChangeDisabled />);
    expect(screen.getByRole<HTMLButtonElement>('button', { name: messages.DataLocations.changeSourceLogDirectory }).disabled).toBe(true);
  });
});
