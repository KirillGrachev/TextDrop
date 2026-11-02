/** Команды и события сидирования стартового каталога. */
import { listen, type UnlistenFn } from '@tauri-apps/api/event';

import { invokeCommand } from '@/api/backend';
import type { SeedEventDto, SeedStatusDto, SeedSummaryDto } from '@/api/contracts';

/** Состояние сидирования: оверлей первого запуска и баннер ошибки. */
export async function seedStatus(): Promise<SeedStatusDto> {
  return invokeCommand<SeedStatusDto>('seed_status');
}

/** Повторная попытка наполнения (кнопка «Повторить»). */
export async function seedRun(): Promise<SeedSummaryDto> {
  return invokeCommand<SeedSummaryDto>('seed_run');
}

/** Подписка на live-события канала `seed` (прогресс первого запуска). */
export async function onSeedEvent(handler: (event: SeedEventDto) => void): Promise<UnlistenFn> {
  return listen<SeedEventDto>('seed', (message) => handler(message.payload));
}
