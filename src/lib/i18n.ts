import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';

import en from '@/locales/en.json';
import ru from '@/locales/ru.json';

// Locales are bundled statically: the application is offline, there is no
// language CDN. The starting language follows the OS locale reported by the
// WebView (Russian for ru-*, English otherwise); the switch lives in Settings
// and is persisted in the store (store/useAppStore.ts).

/** OS language, falling back to English when the platform reports nothing. */
export function detectLanguage(): 'ru' | 'en' {
  const reported =
    typeof navigator !== 'undefined' ? (navigator.languages?.[0] ?? navigator.language) : '';
  return reported?.toLowerCase().startsWith('ru') ? 'ru' : 'en';
}
void i18n.use(initReactI18next).init({
  resources: {
    ru: { translation: ru },
    en: { translation: en },
  },
  lng: detectLanguage(),
  fallbackLng: 'en',
  interpolation: { escapeValue: false },
  returnNull: false,
});

export default i18n;
