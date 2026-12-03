import { motion } from 'motion/react';
import { useTranslation } from 'react-i18next';

/** Splash shown until the store is hydrated and the window is revealed. */
export function SplashScreen() {
  const { t } = useTranslation();
  return (
    <motion.div
      key="splash"
      exit={{ opacity: 0 }}
      className="flex flex-col items-center justify-center h-[100dvh] w-full bg-background gap-4"
      role="status"
      aria-live="polite"
    >
      <motion.span
        animate={{ scale: [1, 1.06, 1] }}
        transition={{ duration: 1.2, repeat: Infinity, ease: 'easeInOut' }}
        className="grid place-items-center w-14 h-14 rounded-2xl bg-primary text-white shadow-lg shadow-primary/30"
      >
        <pre className="art-pre text-[10px] leading-[1.1] select-none" aria-hidden>
          {'/\\_/\\\n( o.o )\n > ^ <'}
        </pre>
      </motion.span>
      <div className="text-lg font-extrabold tracking-wide text-foreground">TextDrop</div>
      <div className="text-sm text-muted">{t('splash.loading')}</div>
    </motion.div>
  );
}
