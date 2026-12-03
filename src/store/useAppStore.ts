import { detectLanguage } from '@/lib/i18n';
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
  /**
   * A pending request to focus the catalog search field.
   *
   * Ctrl/Cmd+K is handled by the shell, but the catalog is a lazy route: the
   * field does not exist yet when the shortcut fires. The screen consumes the
   * request when it mounts instead of the shell guessing a frame to focus on.
   */
  searchFocusPending: boolean;
  setTheme: (theme: ThemeName) => void;
  setLanguage: (language: LanguageCode) => void;
  setAnimationsEnabled: (enabled: boolean) => void;
  unlockNsfw: (age: number) => boolean;
  lockNsfw: () => void;
  setAboutOpen: (open: boolean) => void;
  requestSearchFocus: () => void;
  clearSearchFocus: () => void;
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
      language: detectLanguage(),
      animationsEnabled: true,
      nsfwUnlocked: false,
      nsfwAgeConfirmedAt: null,
      aboutOpen: false,
      searchFocusPending: false,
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
      requestSearchFocus: () => set({ searchFocusPending: true }),
      clearSearchFocus: () => set({ searchFocusPending: false }),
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
