import { ApiError } from '@/api/backend';

/**
 * Нормализация произвольной ошибки к коду контракта для тостов и empty-state.
 * Неизвестные ошибки не теряются: код INTERNAL покажет общее сообщение,
 * а текст ошибки попадёт в консоль разработчика.
 */
export function describeError(error: unknown): ApiError {
  const normalized = error instanceof ApiError ? error : ApiError.from(error);
  if (!(error instanceof ApiError)) {
    console.error('[TextDrop] необработанная ошибка IPC:', error);
  }
  return normalized;
}
