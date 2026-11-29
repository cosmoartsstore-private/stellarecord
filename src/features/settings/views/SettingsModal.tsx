import { messages } from '../../../messages/ja';
import type { ReactNode } from 'react';
import { StellaIcon, stellaIconNames } from '../../../shared/components/Icons';
import { closeDialog, closeDialogOnBackdrop, useModalDialog } from '../../../shared/hooks/useModalDialog';
import styles from './SettingsModal.module.css';

interface SettingsModalProps {
  children: ReactNode;
  onClose: () => void;
}

/** アプリ設定をまとめて表示するモーダル。 */
export function SettingsModal({ children, onClose }: SettingsModalProps) {
  const dialogRef = useModalDialog();

  return (
    <dialog ref={dialogRef} className={styles.dialog} aria-labelledby="settings-title" onClose={onClose} onMouseDown={closeDialogOnBackdrop}>
      <header className={styles.header}>
        <h2 id="settings-title" className={styles.title} tabIndex={-1} autoFocus>{messages.common.settings}</h2>
        <button type="button" className={styles.closeButton} onClick={closeDialog} aria-label={messages.SettingsModal.close}><StellaIcon name={stellaIconNames.close} /></button>
      </header>
      <div className={styles.body}>{children}</div>
    </dialog>
  );
}
