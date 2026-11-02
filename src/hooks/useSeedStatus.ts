import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect, useState } from 'react';

import { isTauri } from '@/api/backend';
import type { SeedEventDto } from '@/api/contracts';
import { onSeedEvent, seedStatus } from '@/api/seed';
import { catalogKeys } from '@/hooks/useCatalog';

/**
 * Статус сидирования + live-события канала `seed`.
 * Любое событие инвалидирует выдачу каталога: новые работы появляются
 * в UI без ручного обновления, как только транзакция сида закоммичена.
 */
export function useSeedStatus() {
  const queryClient = useQueryClient();
  const [lastEvent, setLastEvent] = useState<SeedEventDto | null>(null);

  const status = useQuery({
    queryKey: ['seed', 'status'],
    queryFn: seedStatus,
    enabled: isTauri(),
    placeholderData: {
      state: 'empty',
      total: 0,
      seeded: 0,
      lastError: null,
      seededAt: null,
    },
  });

  useEffect(() => {
    if (!isTauri()) {
      return;
    }
    let unlisten: (() => void) | null = null;
    void onSeedEvent((event) => {
      setLastEvent(event);
      if (event.state === 'finished' || event.state === 'error') {
        void queryClient.invalidateQueries({ queryKey: ['seed', 'status'] });
        void queryClient.invalidateQueries({ queryKey: ['arts'] });
        void queryClient.invalidateQueries({ queryKey: catalogKeys.categories });
      }
    }).then((fn) => {
      unlisten = fn;
    });
    return () => unlisten?.();
  }, [queryClient]);

  return { status: status.data ?? null, lastEvent };
}
