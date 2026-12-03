import { beforeEach, describe, expect, it } from 'vitest';

import { MIN_ADULT_AGE, useAppStore } from '@/store/useAppStore';

beforeEach(() => {
  useAppStore.setState({
    theme: 'system',
    language: 'ru',
    animationsEnabled: true,
    nsfwUnlocked: false,
    nsfwAgeConfirmedAt: null,
    aboutOpen: false,
  });
});

describe('NSFW age gate', () => {
  it('unlocks at the minimum adult age', () => {
    expect(useAppStore.getState().unlockNsfw(MIN_ADULT_AGE)).toBe(true);
    expect(useAppStore.getState().nsfwUnlocked).toBe(true);
    expect(useAppStore.getState().nsfwAgeConfirmedAt).toBeTypeOf('number');
  });

  it('refuses minors, non-integers and nonsense without touching state', () => {
    for (const age of [17, 0, -1, Number.NaN, Infinity, 18.5, 121]) {
      expect(useAppStore.getState().unlockNsfw(age)).toBe(false);
      expect(useAppStore.getState().nsfwUnlocked).toBe(false);
      expect(useAppStore.getState().nsfwAgeConfirmedAt).toBeNull();
    }
  });

  it('locks again and clears the confirmation timestamp', () => {
    useAppStore.getState().unlockNsfw(30);
    useAppStore.getState().lockNsfw();
    expect(useAppStore.getState().nsfwUnlocked).toBe(false);
    expect(useAppStore.getState().nsfwAgeConfirmedAt).toBeNull();
  });
});

describe('persisted settings', () => {
  it('keeps preferences and drops session state', () => {
    useAppStore.getState().unlockNsfw(30);
    useAppStore.getState().setAboutOpen(true);
    useAppStore.getState().setTheme('dark');

    const options = useAppStore.persist.getOptions();
    const persisted = options.partialize?.(useAppStore.getState()) as Record<string, unknown>;
    expect(persisted).toEqual({ theme: 'dark', language: 'ru', animationsEnabled: true });
    expect(persisted).not.toHaveProperty('nsfwUnlocked');
    expect(persisted).not.toHaveProperty('aboutOpen');
  });

  it('stores language and animation preferences', () => {
    useAppStore.getState().setLanguage('en');
    useAppStore.getState().setAnimationsEnabled(false);
    expect(useAppStore.getState().language).toBe('en');
    expect(useAppStore.getState().animationsEnabled).toBe(false);
  });
});
