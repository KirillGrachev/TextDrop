import { create } from 'zustand';
import { persist } from 'zustand/middleware';

/** Тема оформления (тёмная появится в M3, каркас готов сейчас). */
export type ThemeName = 'light' | 'dark' | 'system';

/** Язык интерфейса: ru/en, переключатель в «О программе». */
export type LanguageCode = 'ru' | 'en';

interface AppStoreState {
  theme: ThemeName;
  language: LanguageCode;
  animationsEnabled: boolean;
  /** NSFW-контент разблокирован пользователем (тумблер каталога). */
  nsfwUnlocked: boolean;
  /** Timestamp подтверждения возраста >= 18; null — age-gate не пройден. */
  nsfwAgeConfirmedAt: number | null;
  /** Модалка «О программе» открыта. */
  aboutOpen: boolean;
  setTheme: (theme: ThemeName) => void;
  setLanguage: (language: LanguageCode) => void;
  setAnimationsEnabled: (enabled: boolean) => void;
  unlockNsfw: (age: number) => boolean;
  lockNsfw: () => void;
  setAboutOpen: (open: boolean) => void;
}

/**
 * Персистентные настройки приложения.
 * age-gate NSFW: unlockNsfw возвращает false и не меняет состояние,
 * если указанный возраст младше 18 — модалка остаётся открытой.
 */
export const useAppStore = create<AppStoreState>()(
  persist(
    (set) => ({
      theme: 'light',
      language: 'ru',
      animationsEnabled: true,
      nsfwUnlocked: false,
      nsfwAgeConfirmedAt: null,
      aboutOpen: false,
      setTheme: (theme) => set({ theme }),
      setLanguage: (language) => set({ language }),
      setAnimationsEnabled: (animationsEnabled) => set({ animationsEnabled }),
      unlockNsfw: (age) => {
        if (!Number.isFinite(age) || age < 18) {
          return false;
        }
        set({ nsfwUnlocked: true, nsfwAgeConfirmedAt: Date.now() });
        return true;
      },
      lockNsfw: () => set({ nsfwUnlocked: false, nsfwAgeConfirmedAt: null }),
      setAboutOpen: (aboutOpen) => set({ aboutOpen }),
    }),
    { name: 'textdrop-store' },
  ),
);
