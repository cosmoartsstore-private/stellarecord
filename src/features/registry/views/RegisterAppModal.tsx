import { messages } from '../../../messages/ja';
import { getFileNameFromPath } from '../../../shared/lib/pathUtils';
import { useRef, useState } from 'react';
import { closeDialog, preventDialogCancel, useModalDialog } from '../../../shared/hooks/useModalDialog';
import shared from '../../../shared/styles/shared.module.css';
import styles from './RegistrySection.module.css';
import { extractExeDisplayName, pickExeFile } from '../services/registryService';

interface RegisterAppModalProps {
  isSubmitting?: boolean;
  onClose: () => void;
  onConfirm: (path: string, name: string, description: string) => void;
}

/** 外部アプリ（exe）の実行ファイルパス・表示名・説明を入力して登録するモーダル。 */
export function RegisterAppModal({ isSubmitting = false, onClose, onConfirm }: RegisterAppModalProps) {
  const [path, setPath] = useState('');
  const [name, setName] = useState('');
  const [description, setDescription] = useState('');
  const dialogRef = useModalDialog();

  // 直前に自動補完で入れた名前。ユーザーが手動編集した場合は ref と現値が乖離するため、
  // 次の exe 選択時に上書きしてよいかどうかを判定できる。
  const lastSuggestedNameRef = useRef('');
  const fileSelectionGenerationRef = useRef(0);
  const nameEditGenerationRef = useRef(0);

  /** exe ファイルを選択し、名前未入力なら表示名を自動補完するハンドラ。 */
  const handlePickFile = async () => {
    const selectionGeneration = ++fileSelectionGenerationRef.current;
    const nameEditGeneration = nameEditGenerationRef.current;
    try {
      const selected = await pickExeFile();
      if (!selected || selectionGeneration !== fileSelectionGenerationRef.current) return;
      setPath(selected);

      // 既存の値が空、または前回の補完値そのままの場合のみ自動補完で上書きする。
      const hasUserEdited = name.length > 0 && name !== lastSuggestedNameRef.current;
      if (hasUserEdited || nameEditGeneration !== nameEditGenerationRef.current) return;

      let suggested = '';
      try {
        suggested = await extractExeDisplayName(selected);
      } catch {
        const fileName = getFileNameFromPath(selected);
        suggested = fileName.replace(/\.exe$/i, '');
      }
      // 表示名の取得中に行ったEXEの再選択と手入力を優先する。
      if (selectionGeneration !== fileSelectionGenerationRef.current || nameEditGeneration !== nameEditGenerationRef.current) return;
      setName(suggested);
      lastSuggestedNameRef.current = suggested;
    } catch {
      // ファイル選択ダイアログのキャンセルやエラーは無視
    }
  };

  const canSubmit = !isSubmitting && path.length > 0 && name.trim().length > 0;

  return (
    <dialog ref={dialogRef} className={shared.modalOverlay} aria-labelledby="register-app-title" aria-describedby="register-app-description" aria-busy={isSubmitting} onClose={onClose} onCancel={isSubmitting ? preventDialogCancel : undefined}>
      <div className={shared.modalContent}>
        <h3 id="register-app-title" tabIndex={-1} autoFocus>{messages.RegisterApp.title}</h3>
        <p id="register-app-description">{messages.RegisterApp.description}</p>
        <div className={styles.registerForm}>
          <div className={styles.formField}>
            <label htmlFor="register-app-executable">{messages.RegisterApp.executableLabel}</label>
            <div className={styles.filePickerRow}>
              <input id="register-app-executable" type="text" className={styles.formInput} value={path} readOnly placeholder={messages.RegisterApp.executablePlaceholder} />
              <button type="button" className={shared.btn} disabled={isSubmitting} onClick={() => {
                  void handlePickFile();
                }}>{messages.RegisterApp.browse}</button>
            </div>
          </div>
          <label className={styles.formField}>
            <span>{messages.RegisterApp.nameLabel}</span>
            <input type="text" className={styles.formInput} value={name} onChange={(e) => {
                nameEditGenerationRef.current += 1;
                setName(e.target.value);
              }} placeholder={messages.RegisterApp.namePlaceholder} />
          </label>
          <label className={styles.formField}>
            <span>{messages.RegisterApp.descriptionLabel}</span>
            <input type="text" className={styles.formInput} value={description} onChange={(e) => {
                setDescription(e.target.value);
              }} placeholder={messages.RegisterApp.descriptionPlaceholder} />
          </label>
        </div>
        <div className={shared.modalActions}>
          <button type="button" className={shared.btn} disabled={isSubmitting} onClick={closeDialog}>{messages.common.cancel}</button>
          <button type="button" className={`${shared.btn} ${shared.primary}`} disabled={!canSubmit} onClick={() => {
              onConfirm(path, name.trim(), description);
            }}>{messages.common.register}</button>
        </div>
      </div>
    </dialog>
  );
}
