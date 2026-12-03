import { afterEach, describe, expect, it } from 'vitest';

import { ApiError, invokeCommand, isTauri } from '@/api/backend';
import { resetDemoCatalog } from '@/api/demo/demoBackend';

afterEach(() => {
  delete (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__;
  resetDemoCatalog();
});

describe('ApiError.from', () => {
  it('keeps an existing ApiError untouched', () => {
    const original = new ApiError({ code: 'NOT_FOUND', message: 'gone' });
    expect(ApiError.from(original)).toBe(original);
  });

  it('reads the object payload Tauri rejects with', () => {
    const error = ApiError.from({ code: 'DB_ERROR', message: 'locked', details: 'x' });
    expect(error.code).toBe('DB_ERROR');
    expect(error.details).toBe('x');
  });

  it('parses a JSON string payload', () => {
    const error = ApiError.from('{"code":"VALIDATION","message":"bad"}');
    expect(error.code).toBe('VALIDATION');
    expect(error.message).toBe('bad');
  });

  it('falls back to INTERNAL for a plain string', () => {
    const error = ApiError.from('something broke');
    expect(error.code).toBe('INTERNAL');
    expect(error.message).toBe('something broke');
  });

  it('falls back to INTERNAL for null and numbers', () => {
    expect(ApiError.from(null).code).toBe('INTERNAL');
    expect(ApiError.from(42).message).toBe('42');
  });

  it('defaults a missing code to INTERNAL', () => {
    expect(new ApiError({ message: 'x' }).code).toBe('INTERNAL');
    expect(new ApiError({}).message).toBe('UNKNOWN_ERROR');
  });
});

describe('ApiError localization', () => {
  it('maps an unknown code to INTERNAL but keeps the original', () => {
    const error = new ApiError({ code: 'MADE_UP', message: 'x' });
    expect(error.hasKnownCode()).toBe(false);
    expect(error.localeCode()).toBe('INTERNAL');
    expect(error.code).toBe('MADE_UP');
  });

  it('keeps a contract code as is', () => {
    expect(new ApiError({ code: 'SEED_PARSE' }).localeCode()).toBe('SEED_PARSE');
  });
});

describe('environment routing', () => {
  it('detects a plain browser', () => {
    expect(isTauri()).toBe(false);
  });

  it('detects the Tauri internals object', () => {
    (window as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ = {};
    expect(isTauri()).toBe(true);
  });

  it('serves catalog commands from the demo backend in a browser', async () => {
    await expect(invokeCommand<string>('ping')).resolves.toBe('pong');
  });

  it('refuses window commands outside the desktop', async () => {
    await expect(invokeCommand('show_main_window')).rejects.toMatchObject({
      code: 'NOT_RUNNING_IN_DESKTOP',
    });
  });
});
