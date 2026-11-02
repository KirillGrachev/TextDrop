/**
 * DTO-контракты Rust-бэкенда.
 *
 * Типы зеркалят serde-структуры (`rename_all = "camelCase"`) из
 * `src-tauri/src/services/*`. Любое изменение контракта на бэкенде
 * должно сопровождаться правкой здесь — это единственная точка правды.
 */

/** Стабильные коды ошибок бэкенда (зеркало `AppError::code()`). */
export const ERROR_CODES = [
  'DB_ERROR',
  'VALIDATION',
  'NOT_FOUND',
  'SEED_NETWORK',
  'SEED_PARSE',
  'INTERNAL',
  'NOT_RUNNING_IN_DESKTOP',
] as const;

/** Код ошибки IPC — элемент {@link ERROR_CODES}. */
export type ErrorCode = (typeof ERROR_CODES)[number];

/** Статус сидирования стартового каталога (контракт команды `seed_status`, M1). */
export interface SeedStatusDto {
  state: 'empty' | 'running' | 'done' | 'error';
  total: number | null;
  fetched: number | null;
  lastError: string | null;
  seededAt: number | null;
}

/** Фаза live-события канала `seed` (M1). */
export type SeedEventState = 'started' | 'progress' | 'finished' | 'error';

/** Событие канала `seed` (M1). */
export interface SeedEventDto {
  state: SeedEventState;
  fetched?: number;
  total?: number;
  message?: string;
}
