import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useEffect } from 'react';
import { create } from 'zustand';

import type { SeedEventDto } from '@/api/contracts';
import { onSeedEvent, seedStatus } from '@/api/seed';
import { catalogKeys } from '@/hooks/useCatalog';

interface SeedEventState {
  lastEvent: SeedEventDto | null;
  setLastEvent: (event: SeedEventDto) => void;
}

/**
 * The latest `seed` event, held outside React so exactly one subscription
 * feeds every consumer. The overlay and the catalog banner used to each open
 * their own channel listener.
 */
const useSeedEventStore = create<SeedEventState>((set) => ({
  lastEvent: null,
  setLastEvent: (lastEvent) => set({ lastEvent }),
}));

/**
 * Subscribe to the `seed` channel. Mount once, at the shell level.
 *
 * The unsubscribe function arrives asynchronously, so a `cancelled` flag is
 * required: without it, unmounting before `listen` resolved leaked the listener
 * for the lifetime of the window (StrictMode mounts effects twice in dev).
 */
export function useSeedEvents(): void {
  const queryClient = useQueryClient();
  const setLastEvent = useSeedEventStore((state) => state.setLastEvent);

  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | null = null;

    void onSeedEvent((event) => {
      setLastEvent(event);
      if (event.state === 'finished' || event.state === 'error') {
        void queryClient.invalidateQueries({ queryKey: ['seed', 'status'] });
        void queryClient.invalidateQueries({ queryKey: ['arts'] });
        void queryClient.invalidateQueries({ queryKey: catalogKeys.categories });
      }
    }).then((fn) => {
      if (cancelled) {
        fn();
        return;
      }
      unlisten = fn;
    });

    return () => {
      cancelled = true;
      unlisten?.();
      unlisten = null;
    };
  }, [queryClient, setLastEvent]);
}

/** Seeding status plus the latest live event. Safe to call from any screen. */
export function useSeedStatus() {
  const lastEvent = useSeedEventStore((state) => state.lastEvent);
  const status = useQuery({
    queryKey: ['seed', 'status'],
    queryFn: seedStatus,
    placeholderData: { state: 'empty', total: 0, seeded: 0 },
  });

  return { status: status.data ?? null, lastEvent };
}
