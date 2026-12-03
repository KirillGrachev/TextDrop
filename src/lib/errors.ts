import { ApiError } from '@/api/backend';

/**
 * Normalize any thrown value to a contract code for toasts and empty states.
 *
 * Unknown errors are not lost: `localeCode()` falls back to INTERNAL for the
 * message while the original text stays available for the developer console.
 */
export function describeError(error: unknown): ApiError {
  const normalized = error instanceof ApiError ? error : ApiError.from(error);
  if (!(error instanceof ApiError)) {
    console.error('[TextDrop] unhandled IPC error:', error);
  }
  return normalized;
}
