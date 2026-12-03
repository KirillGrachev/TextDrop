/**
 * The bridge to the backend.
 *
 * The only module that knows about `invoke` and the shape of a Tauri rejection.
 * Inside Tauri the call goes to Rust; in a plain browser it goes to the
 * in-memory demo catalog, so `npm run dev` and the Playwright suite exercise
 * the real screens. Every failure is normalized to {@link ApiError} with a
 * stable `code`, so the UI localizes without parsing strings.
 */
import { invoke } from '@tauri-apps/api/core';

import { demoHandles, demoInvoke } from '@/api/demo/demoBackend';
import { ApiError } from '@/api/errors';

export { ApiError } from '@/api/errors';
export type { BackendErrorPayload } from '@/api/errors';

/** Whether we run inside a Tauri WebView (a plain browser gets the demo). */
export function isTauri(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

/** Typed command call with error normalization. */
export async function invokeCommand<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<T> {
  if (!isTauri()) {
    if (!demoHandles(command)) {
      throw new ApiError({
        code: 'NOT_RUNNING_IN_DESKTOP',
        message: `command ${command} needs the desktop app`,
      });
    }
    return demoInvoke<T>(command, args);
  }
  try {
    return await invoke<T>(command, args);
  } catch (error) {
    throw ApiError.from(error);
  }
}
