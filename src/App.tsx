import { useEffect, useState } from 'react';
import { Route, Routes } from 'react-router-dom';
import { AnimatePresence, MotionConfig, motion } from 'motion/react';
import { Toaster } from 'sonner';
import { useTranslation } from 'react-i18next';

import { isTauri } from '@/api/backend';
import { showMainWindow } from '@/api/system';
import { ErrorBoundary } from '@/components/ErrorBoundary';
import { FirstRunOverlay } from '@/components/FirstRunOverlay';
import { Sidebar } from '@/components/Sidebar';
import { SplashScreen } from '@/components/SplashScreen';
import { TitleBar } from '@/components/TitleBar';
import { AboutModal } from '@/features/about/AboutModal';
import { AddView } from '@/features/add/AddView';
import { ArtView } from '@/features/art/ArtView';
import { CatalogView } from '@/features/catalog/CatalogView';
import { HomeView } from '@/features/home/HomeView';
import { useDesktopEnvironment } from '@/hooks/useDesktopEnvironment';
import { useSeedEvents } from '@/hooks/useSeedStatus';
import { useTheme } from '@/hooks/useTheme';
import i18n from '@/lib/i18n';
import { cn } from '@/lib/utils';
import { useAppStore } from '@/store/useAppStore';

/** Minimum splash duration: long enough to avoid a flash, short enough to feel instant. */
const SPLASH_MS = 400;

/** Root component: window shell, splash and screen routing. */
export default function App() {
  useDesktopEnvironment();
  useTheme();
  // One subscription for the whole shell; screens only read the status.
  useSeedEvents();
  const { t } = useTranslation();

  const language = useAppStore((state) => state.language);
  const animationsEnabled = useAppStore((state) => state.animationsEnabled);
  const aboutOpen = useAppStore((state) => state.aboutOpen);
  const setAboutOpen = useAppStore((state) => state.setAboutOpen);

  const [showSplash, setShowSplash] = useState(true);

  // The interface language follows the persisted setting. i18n is already
  // initialized statically in main.tsx: the previous dynamic import re-entered
  // the module on every language change for no benefit.
  useEffect(() => {
    if (i18n.language !== language) {
      void i18n.changeLanguage(language);
    }
    // index.html ships lang="ru"; without this a screen reader announces the
    // English interface with Russian pronunciation rules.
    document.documentElement.lang = language;
  }, [language]);

  useEffect(() => {
    document.documentElement.classList.toggle('disable-animations', !animationsEnabled);
  }, [animationsEnabled]);

  // Rust shows the window once the shell is ready, so the user never sees an
  // empty WebView frame. The call is also made if the splash timer is cleared
  // early by an unmount, otherwise a frameless window could stay invisible.
  useEffect(() => {
    const timer = setTimeout(() => setShowSplash(false), SPLASH_MS);
    return () => clearTimeout(timer);
  }, []);

  useEffect(() => {
    if (showSplash || !isTauri()) {
      return;
    }
    void showMainWindow().catch((error: unknown) => {
      console.error('[TextDrop] cannot show the main window:', error);
    });
  }, [showSplash]);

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
            className={cn(
              'flex flex-col h-[100dvh] w-full bg-background text-foreground overflow-hidden',
              'font-sans cursor-default select-none',
            )}
          >
            <header role="banner">
              <TitleBar title={t('app.title')} />
            </header>

            <div className="flex flex-1 min-h-0">
              <Sidebar />
              <main className="flex-1 min-w-0 overflow-y-auto relative">
                <FirstRunOverlay />
                <ErrorBoundary
                  title={t('crash.title')}
                  message={t('crash.message')}
                  retryLabel={t('crash.retry')}
                >
                  <Routes>
                    <Route path="/" element={<HomeView />} />
                    <Route path="/catalog" element={<CatalogView />} />
                    <Route path="/art/:id" element={<ArtView />} />
                    <Route path="/add" element={<AddView />} />
                    <Route path="*" element={<HomeView />} />
                  </Routes>
                </ErrorBoundary>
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
