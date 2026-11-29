import { messages } from '../../../messages/ja';
import shared from '../../../shared/styles/shared.module.css';
import styles from './DataLocationList.module.css';

interface DataLocationListProps {
  sourceLogPath: string;
  logArchivePath: string;
  databasePath: string;
  isLoading?: boolean;
  isSourceLogChangeDisabled?: boolean;
  onChangeSourceLogDirectory?: () => void;
}

/** ログ読込元と、ログアーカイブ・DBの実効保存先を表示する。 */
export function DataLocationList({ sourceLogPath, logArchivePath, databasePath, isLoading = false, isSourceLogChangeDisabled = false, onChangeSourceLogDirectory }: DataLocationListProps) {
  const displayPath = (path: string) => {
    if (isLoading) return messages.common.loading;
    return path.length > 0 ? path : messages.DataLocations.unavailable;
  };

  return (
    <dl className={styles.list} aria-busy={isLoading}>
      <div className={styles.item}>
        <dt>{messages.DataLocations.sourceLogs}</dt>
        <dd className={styles.editablePath}>
          <span className={styles.sourcePath} title={sourceLogPath}>{isLoading ? messages.common.loading : sourceLogPath || messages.DataLocations.sourceUnavailable}</span>
          {onChangeSourceLogDirectory && <button type="button" className={`${shared.btn} ${styles.changeButton}`} onClick={onChangeSourceLogDirectory} disabled={isLoading || isSourceLogChangeDisabled} aria-label={messages.DataLocations.changeSourceLogDirectory}>{messages.common.change}</button>}
        </dd>
      </div>
      <div className={styles.item}>
        <dt>{messages.DataLocations.logs}</dt>
        <dd title={logArchivePath}>{displayPath(logArchivePath)}</dd>
      </div>
      <div className={styles.item}>
        <dt>{messages.DataLocations.database}</dt>
        <dd title={databasePath}>{displayPath(databasePath)}</dd>
      </div>
    </dl>
  );
}
