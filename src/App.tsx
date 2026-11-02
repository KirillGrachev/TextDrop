import { useEffect, useState } from 'react';
import { Route, Routes } from 'react-router-dom';
import { AnimatePresence, MotionConfig, motion } from 'motion/react';
import { Toaster } from 'sonner';
import { useTranslation } from 'react-i18next';

import { isTauri } from '@/api/backend';
import { showMainWindow } from '@/api/system';
import { SplashScreen } from '@/components/SplashScreen';
import { Sidebar } from '@/components/Sidebar';
import { TitleBar } from '@/components/TitleBar';
import { AddView } from '@/features/add/AddView';
import { AboutModal } from '@/features/about/AboutModal';
import { ArtView } from '@/features/art/ArtView';
import { CatalogView } from '@/features/catalog/CatalogView';
import { HomeView } from '@/features/home/HomeView';
import { FirstRunOverlay } from '@/components/FirstRunOverlay';
import { useDesktopEnvironment } from '@/hooks/useDesktopEnvironment';
import { useAppStore } from '@/store/useAppStore';

/** Корневой компонент: оболочка окна, splash и роутинг экранов. */
export default function App() {
  useDesktopEnvironment();
  const { t } = useTranslation();

  const language = useAppStore((state) => state.language);
  const animationsEnabled = useAppStore((state) => state.animationsEnabled);
  const aboutOpen = useAppStore((state) => state.aboutOpen);
  const setAboutOpen = useAppStore((state) => state.setAboutOpen);

  const [showSplash, setShowSplash] = useState(true);

  // Язык интерфейса следует за сохранённой настройкой стора.
  useEffect(() => {
    void import('@/lib/i18n').then(({ default: i18n }) => {
      if (i18n.language !== language) {
        void i18n.changeLanguage(language);
      }
    });
  }, [language]);

  // Окно показываем из Rust, когда оболочка готова: пользователь не видит
  // пустую webview-рамку ни в десктопе, ни в демо-режиме браузера.
  useEffect(() => {
    const timer = setTimeout(() => {
      setShowSplash(false);
      if (isTauri()) {
        void showMainWindow();
      }
    }, 400);
    return () => clearTimeout(timer);
  }, []);

  return (
    <MotionConfig reducedMotion={animationsEnabled ? 'never' : 'always'}>
      <AnimatePresence mode="wait">
        {showSplash ? (
          <SplashScreen key="splash" />
        ) : (
          <motion.div
            key="app"
            initial={{ opacity: 0 }}
            animate={{ opacity: 1 }}
            transition={{ duration: 0.25, ease: 'easeInOut' }}
            className="flex flex-col h-[100dvh] w-full bg-background text-foreground overflow-hidden font-sans cursor-default select-none"
          >
            <header role="banner">
              <TitleBar title={t('app.title')} />
            </header>

            <div className="flex flex-1 min-h-0">
              <Sidebar />
              <main className="flex-1 min-w-0 overflow-y-auto relative">
                <FirstRunOverlay />
                <Routes>
                  <Route path="/" element={<HomeView />} />
                  <Route path="/catalog" element={<CatalogView />} />
                  <Route path="/art/:id" element={<ArtView />} />
                  <Route path="/add" element={<AddView />} />
                  <Route path="*" element={<HomeView />} />
                </Routes>
              </main>
            </div>

            {aboutOpen && <AboutModal onClose={() => setAboutOpen(false)} />}

            <Toaster
              position="bottom-right"
              duration={3500}
              closeButton
              richColors
              visibleToasts={3}
              expand={false}
              toastOptions={{
                className:
                  'border border-border shadow-2xl rounded-lg bg-surface text-foreground text-[0.85rem] font-semibold p-4 z-[99999]',
                style: { fontFamily: 'inherit' },
              }}
            />
          </motion.div>
        )}
      </AnimatePresence>
    </MotionConfig>
  );
}
