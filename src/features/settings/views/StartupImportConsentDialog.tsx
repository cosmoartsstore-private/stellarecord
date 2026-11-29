import type { KeyboardEvent } from 'react';
import { messages } from '../../../messages/ja';
import shared from '../../../shared/styles/shared.module.css';
import { preventDialogCancel, useModalDialog } from '../../../shared/hooks/useModalDialog';
import { DataLocationList } from './DataLocationList';
import styles from './StartupImportConsentDialog.module.css';

interface StartupImportConsentDialogProps {
  sourceLogPath: string;
  logArchivePath: string;
  databasePath: string;
  isSaving: boolean;
  canDismiss?: boolean;
  onDismiss?: () => void;
  onChangeSourceLogDirectory?: () => void;
  onAllow: () => void;
  onDecline: () => void;
}

/** ログ取り込みの保存先と、今回および次回以降の自動実行について許可を求める。 */
export function StartupImportConsentDialog(props: StartupImportConsentDialogProps) {
  const { sourceLogPath, logArchivePath, databasePath, isSaving, canDismiss = false, onDismiss, onChangeSourceLogDirectory, onAllow, onDecline } = props;
  const dialogRef = useModalDialog();

  const handleKeyDown = (event: KeyboardEvent<HTMLDialogElement>) => {
    if (!canDismiss && event.key === 'Escape') {
      event.preventDefault();
    }
  };

  const handleClose = () => {
    if (canDismiss) {
      onDismiss?.();
      return;
    }
    // Chromium/WebView2 の CloseWatcher で必須回答ダイアログが強制終了された場合は再表示する。
    if (dialogRef.current?.isConnected && !dialogRef.current.open) {
      dialogRef.current.showModal();
    }
  };

  return (
    <dialog ref={dialogRef} className={shared.modalOverlay} aria-labelledby="startup-import-title" aria-describedby="startup-import-description startup-import-note" onCancel={canDismiss ? undefined : preventDialogCancel} onKeyDown={handleKeyDown} onClose={handleClose}>
      <section className={`${shared.modalContent} ${styles.dialog}`}>
        <h3 id="startup-import-title">{messages.StartupImportConsent.title}</h3>
        <p id="startup-import-description" className={styles.description}>{messages.StartupImportConsent.description}</p>

        <div className={styles.locationPanel}><DataLocationList sourceLogPath={sourceLogPath} logArchivePath={logArchivePath} databasePath={databasePath} isSourceLogChangeDisabled={isSaving} onChangeSourceLogDirectory={onChangeSourceLogDirectory} /></div>

        <p id="startup-import-note" className={styles.note}>{messages.StartupImportConsent.details}</p>

        <div className={shared.modalActions}>
          <button type="button" className={shared.btn} onClick={onDecline} disabled={isSaving} autoFocus>{messages.StartupImportConsent.decline}</button>
          <button type="button" className={`${shared.btn} ${shared.primary}`} onClick={onAllow} disabled={isSaving}>{messages.StartupImportConsent.allow}</button>
        </div>
      </section>
    </dialog>
  );
}
