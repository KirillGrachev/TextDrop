import { create } from 'zustand';
import { persist } from 'zustand/middleware';

/** Colour scheme. `system` follows the OS preference. */
export type ThemeName = 'light' | 'dark' | 'system';

/** Interface language; the switch lives in About. */
export type LanguageCode = 'ru' | 'en';

/** Minimum age that unlocks the 18+ section. */
export const MIN_ADULT_AGE = 18;

interface AppStoreState {
  theme: ThemeName;
  language: LanguageCode;
  animationsEnabled: boolean;
  /** NSFW content unlocked by the user (catalog toggle). */
  nsfwUnlocked: boolean;
  /** Timestamp of the age confirmation; null means the gate was not passed. */
  nsfwAgeConfirmedAt: number | null;
  /** About modal is open. */
  aboutOpen: boolean;
  setTheme: (theme: ThemeName) => void;
  setLanguage: (language: LanguageCode) => void;
  setAnimationsEnabled: (enabled: boolean) => void;
  unlockNsfw: (age: number) => boolean;
  lockNsfw: () => void;
  setAboutOpen: (open: boolean) => void;
}

/**
 * Persisted application settings.
 *
 * The NSFW age gate is strict: `unlockNsfw` returns false and changes nothing
 * unless the value is an integer at least {@link MIN_ADULT_AGE}. `parseInt`
 * used to accept "18abc" as 18.
 */
export const useAppStore = create<AppStoreState>()(
  persist(
    (set) => ({
      theme: 'system',
      language: 'ru',
      animationsEnabled: true,
      nsfwUnlocked: false,
      nsfwAgeConfirmedAt: null,
      aboutOpen: false,
      setTheme: (theme) => set({ theme }),
      setLanguage: (language) => set({ language }),
      setAnimationsEnabled: (animationsEnabled) => set({ animationsEnabled }),
      unlockNsfw: (age) => {
        if (!Number.isInteger(age) || age < MIN_ADULT_AGE || age > 120) {
          return false;
        }
        set({ nsfwUnlocked: true, nsfwAgeConfirmedAt: Date.now() });
        return true;
      },
      lockNsfw: () => set({ nsfwUnlocked: false, nsfwAgeConfirmedAt: null }),
      setAboutOpen: (aboutOpen) => set({ aboutOpen }),
    }),
    {
      name: 'textdrop-store',
      // Modal visibility and the NSFW unlock are session state: a restart must
      // not reopen a dialog or silently keep adult content unlocked.
      partialize: (state) => ({
        theme: state.theme,
        language: state.language,
        animationsEnabled: state.animationsEnabled,
      }),
    },
  ),
);
