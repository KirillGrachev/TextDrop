/** Seeding commands and the live `seed` event channel. */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import { invokeCommand, isTauri } from '@/api/backend';
import type { SeedEventDto, SeedStatusDto, SeedSummaryDto } from '@/api/contracts';

/** Seeding status: first-run overlay and error banner. */
export async function seedStatus(): Promise<SeedStatusDto> {
  return invokeCommand<SeedStatusDto>('seed_status');
}

/** Retry seeding (the "Retry" button). */
export async function seedRun(): Promise<SeedSummaryDto> {
  return invokeCommand<SeedSummaryDto>('seed_run');
}

/**
 * Subscribe to live `seed` events.
 *
 * Outside Tauri there is no event bus, so this resolves to a no-op unsubscribe
 * rather than rejecting: callers can subscribe unconditionally.
 */
export async function onSeedEvent(handler: (event: SeedEventDto) => void): Promise<UnlistenFn> {
  if (!isTauri()) {
    return () => {};
  }
  return listen<SeedEventDto>('seed', (message) => handler(message.payload));
}
