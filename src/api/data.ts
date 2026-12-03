/**
 * Collection transfer.
 *
 * The path always comes from the platform dialog, never from a text field:
 * the command writes or reads exactly the file the user picked.
 */
import { save, open } from '@tauri-apps/plugin-dialog';

import { isTauri, invokeCommand } from '@/api/backend';
import type { ImportSummaryDto } from '@/api/contracts';

/** Ask where to save, then write the collection. Returns the work count. */
export async function exportCatalog(suggestedName: string): Promise<number | null> {
  const path = isTauri()
    ? await save({
        defaultPath: suggestedName,
        filters: [{ name: 'TextDrop catalog', extensions: ['json'] }],
      })
    : suggestedName;
  if (!path) return null;
  return invokeCommand<number>('export_catalog', { path });
}

/** Ask for a file, then merge it into the collection. */
export async function importCatalog(): Promise<ImportSummaryDto | null> {
  const picked = isTauri()
    ? await open({
        multiple: false,
        directory: false,
        filters: [{ name: 'TextDrop catalog', extensions: ['json'] }],
      })
    : 'demo-export.json';
  if (!picked || Array.isArray(picked)) return null;
  return invokeCommand<ImportSummaryDto>('import_catalog', { path: picked });
}
