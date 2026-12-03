import { useQuery } from '@tanstack/react-query';
import { RefreshCw } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { toast } from 'sonner';

import { isTauri } from '@/api/backend';
import { seedRun } from '@/api/seed';
import { appVersion } from '@/api/system';
import { Modal } from '@/components/ui/Modal';
import { Select } from '@/components/ui/Select';
import { describeError } from '@/lib/errors';
import { cn } from '@/lib/utils';
import { useAppStore, type LanguageCode, type ThemeName } from '@/store/useAppStore';

const LANGUAGES: LanguageCode[] = ['ru', 'en'];

/** About: version, language, colour scheme, animations and a catalog refresh. */
export function AboutModal({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const language = useAppStore((state) => state.language);
  const setLanguage = useAppStore((state) => state.setLanguage);
  const theme = useAppStore((state) => state.theme);
  const setTheme = useAppStore((state) => state.setTheme);
  const animationsEnabled = useAppStore((state) => state.animationsEnabled);
  const setAnimationsEnabled = useAppStore((state) => state.setAnimationsEnabled);

  const [refreshing, setRefreshing] = useState(false);

  // The demo backend answers app_version too, so the screen is not blank in a
  // browser; the suffix makes it obvious which build is running.
  const { data: version } = useQuery({
    queryKey: ['system', 'version'],
    queryFn: appVersion,
  });

  return (
    <Modal title={t('about.title')} onClose={onClose}>
      <div className="flex flex-col gap-4">
        <div className="flex items-center gap-3">
          <span className="grid place-items-center w-10 h-10 rounded-xl bg-primary text-white">
            <pre className="art-pre text-[7px] leading-[1.1]" aria-hidden>
              {'/\\_/\\\n(o.o)\n> ^ <'}
            </pre>
          </span>
          <div>
            <div className="font-extrabold text-foreground">TextDrop</div>
            <div className="text-sm text-muted">
              {t('about.version')}: <span className="font-mono">{version ?? '…'}</span>
            </div>
          </div>
        </div>

        <p className="text-sm text-muted leading-relaxed">{t('about.description')}</p>

        <div className="flex flex-col gap-1.5">
          <span className="text-sm font-semibold text-muted">{t('about.language')}</span>
          <div className="flex gap-1 p-1 rounded-lg bg-background border border-border w-fit">
            {LANGUAGES.map((code) => (
              <button
                key={code}
                type="button"
                aria-pressed={language === code}
                onClick={() => setLanguage(code)}
                className={cn(
                  'px-3 h-8 rounded-md text-sm font-bold uppercase transition-colors',
                  language === code
                    ? 'bg-primary text-white'
                    : 'text-muted hover:bg-sidebar-active/70',
                )}
              >
                {code}
              </button>
            ))}
          </div>
        </div>

        <label className="flex flex-col gap-1.5 text-sm font-semibold text-muted">
          {t('about.theme')}
          <Select<ThemeName>
            ariaLabel={t('about.theme')}
            value={theme}
            onChange={setTheme}
            options={[
              { value: 'light', label: t('about.themeLight') },
              { value: 'dark', label: t('about.themeDark') },
              { value: 'system', label: t('about.themeSystem') },
            ]}
          />
        </label>

        <button
          type="button"
          role="switch"
          aria-checked={animationsEnabled}
          onClick={() => setAnimationsEnabled(!animationsEnabled)}
          className="flex items-center gap-2 text-sm font-semibold text-muted w-fit"
        >
          <span
            aria-hidden
            className={cn(
              'w-10 h-6 rounded-full p-0.5 transition-colors',
              animationsEnabled ? 'bg-primary' : 'bg-border',
            )}
          >
            <span
              className={cn(
                'block w-5 h-5 rounded-full bg-card shadow transition-transform',
                animationsEnabled && 'translate-x-4',
              )}
            />
          </span>
          {t('about.animations')}
        </button>

        <div className="text-xs text-muted/80">{t('about.license')} · © Kirill Grachev, 2026</div>

        <button
          type="button"
          disabled={refreshing || !isTauri()}
          title={isTauri() ? undefined : t('about.refreshDesktopOnly')}
          onClick={() => {
            setRefreshing(true);
            seedRun()
              .then((summary) =>
                toast.success(
                  t('about.refreshResult', {
                    inserted: summary.inserted,
                    updated: summary.updated,
                  }),
                ),
              )
              .catch((error: unknown) => {
                const normalized = describeError(error);
                toast.error(t(`errors.${normalized.localeCode()}`, normalized.message));
              })
              .finally(() => setRefreshing(false));
          }}
          className="h-10 px-4 inline-flex items-center gap-2 rounded-lg bg-background border border-border
                     text-sm font-semibold text-foreground hover:border-primary/40 transition
                     disabled:opacity-50 disabled:pointer-events-none w-fit"
        >
          <RefreshCw size={15} className={cn(refreshing && 'animate-spin')} />
          {t('about.refresh')}
        </button>
      </div>
    </Modal>
  );
}
