import { describe, expect, it } from 'vitest';
import { getMsg } from './getMsg';

describe('getMsg', () => {
  it('定義済みキーの文言を返し、名前付き変数を埋め込む', () => {
    expect(getMsg('common.settings')).toBe('設定');
    expect(getMsg('DatabaseSection.sortColumn', { label: 'ID' })).toBe('IDで並べ替え');
    expect(getMsg('LogViewer.searchPosition', { current: 2, total: 5 })).toBe('2 / 5');
  });

  it('未定義キーや不足変数を実行時エラーとして検出する', () => {
    expect(() => getMsg('Unknown.nonExistentKey')).toThrow('定義されていません');
    expect(() => getMsg('DatabaseSection.sortColumn')).toThrow('指定されていません');
  });
});
