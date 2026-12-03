/**
 * Typed backend error and its normalization.
 *
 * Kept separate from `backend.ts` so the demo backend can throw `ApiError`
 * without importing the module that dispatches to it.
 */
import { ERROR_CODES, type ErrorCode } from '@/api/contracts';

/** Error payload as it arrives over IPC: a code for i18n plus diagnostics. */
export interface BackendErrorPayload {
  code?: string;
  message?: string;
  details?: string | null;
}

/** Typed backend/environment error. */
export class ApiError extends Error {
  readonly code: string;
  readonly details: string | null;

  constructor(payload: BackendErrorPayload) {
    super(payload.message || payload.code || 'UNKNOWN_ERROR');
    this.name = 'ApiError';
    this.code = payload.code || 'INTERNAL';
    this.details = payload.details ?? null;
  }

  /** Normalize whatever `invoke` rejected with (object or JSON string). */
  static from(unknownError: unknown): ApiError {
    if (unknownError instanceof ApiError) {
      return unknownError;
    }
    if (typeof unknownError === 'string') {
      try {
        const parsed: unknown = JSON.parse(unknownError);
        if (parsed && typeof parsed === 'object') {
          return new ApiError(parsed as BackendErrorPayload);
        }
      } catch {
        // Not JSON: an ordinary error string.
      }
      return new ApiError({ code: 'INTERNAL', message: unknownError });
    }
    if (unknownError && typeof unknownError === 'object') {
      return new ApiError(unknownError as BackendErrorPayload);
    }
    return new ApiError({ code: 'INTERNAL', message: String(unknownError) });
  }

  /** Whether the code is part of the published contract. */
  hasKnownCode(): boolean {
    return (ERROR_CODES as readonly string[]).includes(this.code);
  }

  /** The contract code to localize, falling back to INTERNAL. */
  localeCode(): ErrorCode {
    return this.hasKnownCode() ? (this.code as ErrorCode) : 'INTERNAL';
  }
}
