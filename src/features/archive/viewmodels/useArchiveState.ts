import { useCallback, useEffect, useRef, useState } from 'react';
import { listen } from '@tauri-apps/api/event';
import { flushSync } from 'react-dom';
import type { ArchiveFileItem, LogViewerChunk, LogViewerData } from '../models/types';
import { launchEnhancedImport, launchStartupArchiveImport, loadArchiveFiles, pickLogFiles, startExternalLogViewerStream, startLogViewerStream } from '../services/archiveService';

/** 受信チャンクをミュータブルバッファへ O(チャンク長) で追記する */
function appendChunkInPlace(target: LogViewerData, chunk: LogViewerChunk): void {
  for (const ts of chunk.timestamps) target.timestamps.push(ts);
  for (const level of chunk.levels) target.levels.push(level);
  for (const category of chunk.categories) target.categories.push(category);
  for (const rawLine of chunk.raw_lines) target.raw_lines.push(rawLine);
  for (const highlight of chunk.highlights) target.highlights.push(highlight);
}

/** 新規ストリーム用の空のLogViewerDataを生成する */
function emptyViewerData(archiveName: string): LogViewerData {
  return {
    archive_name: archiveName,
    source_name: '',
    timestamps: [],
    levels: [],
    categories: [],
    raw_lines: [],
    highlights: [],
  };
}

/**
 * アーカイブファイル一覧とストリーミングログビューアを管理する中核フック
 *
 * ストリーミング設計:
 * 1. openStreamForFile が一意のセッションIDでTauri IPCコマンドを送信
 * 2. Rust側が .tar.zst を解凍・パースし、セッションIDタグ付きで log_viewer_chunk を発行
 * 3. チャンクは pendingChunksRef にバッファされ、100msタイマーで streamBufferRef へ追記し
 *    1回の setLogViewerData でシャロースナップショットをReact状態へ反映（O(N²)コピーを回避）
 * 4. log_viewer_done でストリーム完了を検知し、残バッファを即時フラッシュ
 * 5. セッションID照合により、ファイル切替時の旧ストリームイベントを破棄
 */
export function useArchiveState() {
  const [archiveFiles, setArchiveFiles] = useState<ArchiveFileItem[]>([]);
  const [logViewerData, setLogViewerData] = useState<LogViewerData | null>(null);
  const [isLogViewerLoaded, setIsLogViewerLoaded] = useState(false);
  const [isSwitchingArchiveList, setIsSwitchingArchiveList] = useState(false);
  /** ユーザーが選択した外部ログファイルの絶対パス一覧 */
  const [externalFiles, setExternalFiles] = useState<string[]>([]);

  /** 現在のTauriイベントリスナーの解除コールバック */
  const unlistenRef = useRef<(() => void) | null>(null);
  /** close・ファイル切替後に旧ストリームの非同期処理を無効化する世代番号 */
  const streamGenerationRef = useRef(0);
  /** 受信済み行データを O(N) で蓄積するストリームバッファ */
  const streamBufferRef = useRef<LogViewerData | null>(null);

  // フラッシュ間隔の間にチャンクを蓄積し、React更新を集約する
  const pendingChunksRef = useRef<LogViewerChunk[]>([]);
  const flushTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null);

  /**
   * 外部ファイルが選択されているかどうかを同期的に判定するための ref。
   * setState は次のレンダリングまで反映されないため、選択直後に同期実行される
   * openStreamForFile が古い状態で起動してしまうことを防ぐ。
   */
  const externalFilesRef = useRef<string[]>([]);
  const updateExternalFiles = useCallback((value: string[]) => {
    externalFilesRef.current = value;
    setExternalFiles(value);
  }, []);

  /** イベントリスナーを解除してチャンク受信を停止する */
  const stopStream = useCallback(() => {
    streamGenerationRef.current += 1;
    streamBufferRef.current = null;
    if (flushTimerRef.current) {
      clearTimeout(flushTimerRef.current);
      flushTimerRef.current = null;
    }
    pendingChunksRef.current = [];
    const unlisten = unlistenRef.current;
    unlistenRef.current = null;
    unlisten?.();
  }, []);

  /** 蓄積チャンクを1回のsetLogViewerDataでReact状態に反映する */
  const flushChunks = useCallback(() => {
    flushTimerRef.current = null;
    const chunks = pendingChunksRef.current.splice(0);
    const buffer = streamBufferRef.current;
    if (chunks.length === 0 || !buffer) return;
    for (const chunk of chunks) {
      appendChunkInPlace(buffer, chunk);
    }
    setLogViewerData({ ...buffer });
  }, []);

  /** 指定ファイルのストリーミングビューアセッションを開始する */
  const openStreamForFile = useCallback(
    async (fileKey: string) => {
      stopStream();
      const streamGeneration = streamGenerationRef.current;
      const unlisteners: (() => void)[] = [];
      let isCleanedUp = false;

      const cleanup = () => {
        if (isCleanedUp) return;
        isCleanedUp = true;
        for (const unlisten of unlisteners.splice(0)) {
          unlisten();
        }
        if (unlistenRef.current === cleanup) {
          unlistenRef.current = null;
        }
      };
      const registerUnlisten = (unlisten: () => void) => {
        if (isCleanedUp) {
          unlisten();
          return;
        }
        unlisteners.push(unlisten);
      };
      const isCurrentGeneration = () => streamGenerationRef.current === streamGeneration;

      // listen() の解決前にcloseされても、解決直後に購読を解除できるよう先に登録する。
      unlistenRef.current = cleanup;
      const initialBuffer = emptyViewerData(fileKey);
      streamBufferRef.current = initialBuffer;

      flushSync(() => {
        setLogViewerData({ ...initialBuffer });
        setIsLogViewerLoaded(false);
      });

      const sessionId = `${Date.now().toString(36)}-${Math.random().toString(36).slice(2)}`;

      try {
        const unlistenChunk = await listen<LogViewerChunk>('log_viewer_chunk', (e) => {
          if (isCleanedUp || !isCurrentGeneration() || e.payload.session_id !== sessionId) return;
          pendingChunksRef.current.push(e.payload);
          flushTimerRef.current ??= setTimeout(() => {
            if (isCleanedUp || !isCurrentGeneration()) {
              flushTimerRef.current = null;
              return;
            }
            flushChunks();
          }, 100);
        });
        registerUnlisten(unlistenChunk);
        if (!isCurrentGeneration()) {
          cleanup();
          return fileKey;
        }

        const unlistenDone = await listen<string>('log_viewer_done', (e) => {
          if (isCleanedUp || !isCurrentGeneration() || e.payload !== sessionId) return;
          if (flushTimerRef.current) {
            clearTimeout(flushTimerRef.current);
            flushTimerRef.current = null;
          }
          flushChunks();
          setIsLogViewerLoaded(true);
          cleanup();
        });
        registerUnlisten(unlistenDone);
        if (!isCurrentGeneration()) {
          cleanup();
          return fileKey;
        }

        const isExternal = externalFilesRef.current.includes(fileKey);
        const meta = isExternal
          ? await startExternalLogViewerStream(fileKey, sessionId)
          : await startLogViewerStream(fileKey, sessionId);
        if (isCurrentGeneration()) {
          initialBuffer.source_name = meta.source_name;
          setLogViewerData({ ...initialBuffer });
        }
        return meta.archive_name;
      } catch (error) {
        if (isCurrentGeneration()) {
          stopStream();
          setLogViewerData(null);
          setIsLogViewerLoaded(false);
          throw error;
        }
        cleanup();
        return fileKey;
      }
    },
    [stopStream, flushChunks],
  );

  /** Backendからアーカイブファイル一覧を取得して状態に格納する */
  const loadArchiveSelection = useCallback(async () => {
    const files = await loadArchiveFiles();
    setArchiveFiles(files);
    return files;
  }, []);

  /** インポートモードでアーカイブ選択画面を開く */
  const openEnhancedSync = useCallback(() => loadArchiveSelection(), [loadArchiveSelection]);

  /** 閲覧モードでアーカイブ選択画面を開く（既定アーカイブストア） */
  const openLogViewerSelection = useCallback(async () => {
    stopStream();
    setLogViewerData(null);
    setIsLogViewerLoaded(false);
    updateExternalFiles([]);
    return loadArchiveSelection();
  }, [loadArchiveSelection, stopStream, updateExternalFiles]);

  /**
   * ネイティブダイアログで外部ログファイルを選択し、一覧に追加する。
   * キャンセル時は null を返し、状態は変更しない。
   * 既に選択済みのファイルは重複追加しない。
   */
  const selectExternalLogFiles = useCallback(async (): Promise<string[] | null> => {
    const paths = await pickLogFiles();
    if (paths.length === 0) return null;
    const merged = [...externalFilesRef.current];
    for (const p of paths) {
      if (!merged.includes(p)) merged.push(p);
    }
    updateExternalFiles(merged);
    return merged;
  }, [updateExternalFiles]);

  /** 外部ファイル選択を解除して既定アーカイブストアに戻す */
  const clearExternalLogFiles = useCallback(async () => {
    stopStream();
    setLogViewerData(null);
    setIsLogViewerLoaded(false);
    updateExternalFiles([]);
    setIsSwitchingArchiveList(true);
    try {
      return await loadArchiveSelection();
    } finally {
      setIsSwitchingArchiveList(false);
    }
  }, [loadArchiveSelection, stopStream, updateExternalFiles]);

  /** 選択されたアーカイブファイルのバッチインポートを実行する */
  const executeEnhancedSync = useCallback(async (selectedFiles: string[]) => {
    await launchEnhancedImport(selectedFiles);
  }, []);

  /** 指定ファイルのログビューアを開く */
  const openSelectedLogViewer = useCallback((selectedFileKey: string) => openStreamForFile(selectedFileKey), [openStreamForFile]);

  /** ストリームを破棄してログビューアを閉じる */
  const closeLogViewer = useCallback(() => {
    stopStream();
    setLogViewerData(null);
    setIsLogViewerLoaded(false);
    updateExternalFiles([]);
  }, [stopStream, updateExternalFiles]);

  /** アプリ起動時の一回限りの自動取り込みを実行する */
  const runStartupImport = useCallback(async () => {
    await launchStartupArchiveImport();
  }, []);

  // アンマウント時にイベントリスナーとフラッシュタイマーをクリーンアップ
  useEffect(() => {
    return () => {
      stopStream();
    };
  }, [stopStream]);

  // 空のビューアデータがあり読み込み未完了、またはアーカイブ一覧切替中の場合のみローディング状態
  const isLogViewerLoading =
    isSwitchingArchiveList ||
    (logViewerData !== null && logViewerData.raw_lines.length === 0 && !isLogViewerLoaded);

  return {
    archiveFiles,
    logViewerData,
    isLogViewerLoading,
    isLogViewerLoaded,
    externalFiles,
    openEnhancedSync,
    openLogViewerSelection,
    executeEnhancedSync,
    openSelectedLogViewer,
    closeLogViewer,
    runStartupImport,
    selectExternalLogFiles,
    clearExternalLogFiles,
  };
}
