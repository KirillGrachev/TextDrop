import i18n from 'i18next';
import { initReactI18next } from 'react-i18next';

import en from '@/locales/en.json';
import ru from '@/locales/ru.json';

// Локали загружаются статически: приложение офлайновое, CDN-языков нет.
// Стартовый язык — ru (концепт), переключатель живёт в «О программе»
// и сохраняется в сторе (store/useAppStore.ts).
void i18n.use(initReactI18next).init({
  resources: {
    ru: { translation: ru },
    en: { translation: en },
  },
  lng: 'ru',
  fallbackLng: 'en',
  interpolation: { escapeValue: false },
  returnNull: false,
});

export default i18n;
