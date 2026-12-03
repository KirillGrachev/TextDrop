import { Download, FolderOpen, RefreshCw, Upload } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useQuery } from '@tanstack/react-query';
import { toast } from 'sonner';

import { isTauri } from '@/api/backend';
import { exportCatalog, importCatalog } from '@/api/data';
import { seedRun } from '@/api/seed';
import { logDirectory } from '@/api/system';
import { Select } from '@/components/ui/Select';
import { describeError } from '@/lib/errors';
import { cn } from '@/lib/utils';
import { useAppStore, type LanguageCode, type ThemeName } from '@/store/useAppStore';

/**
 * Settings: interface preferences, collection transfer and diagnostics.
 *
 * These used to live inside About, behind a gear that opened a credits dialog.
 * About keeps the version and the licence; everything the user can change is
 * here, on its own screen with its own route.
 */
export function SettingsView() {
  const { t } = useTranslation();
  const language = useAppStore((state) => state.language);
  const setLanguage = useAppStore((state) => state.setLanguage);
  const theme = useAppStore((state) => state.theme);
  const setTheme = useAppStore((state) => state.setTheme);
  const animationsEnabled = useAppStore((state) => state.animationsEnabled);
  const setAnimationsEnabled = useAppStore((state) => state.setAnimationsEnabled);

  const [busy, setBusy] = useState(false);
  const logs = useQuery({ queryKey: ['system', 'logs'], queryFn: logDirectory, retry: false });

  function report(error: unknown) {
    const normalized = describeError(error);
    toast.error(t(`errors.${normalized.localeCode()}`, normalized.message));
  }

  async function runTransfer(action: 'export' | 'import') {
    if (!isTauri()) {
      toast.error(t('settings.transferDesktopOnly'));
      return;
    }
    setBusy(true);
    try {
      if (action === 'export') {
        const count = await exportCatalog('textdrop-catalog.json');
        if (count == null) toast.info(t('settings.cancelled'));
        else toast.success(t('settings.exported', { count }));
      } else {
        const summary = await importCatalog();
        if (!summary) toast.info(t('settings.cancelled'));
        else
          toast.success(
            t('settings.imported', { added: summary.artsAdded, updated: summary.artsUpdated }),
          );
      }
    } catch (error) {
      report(error);
    } finally {
      setBusy(false);
    }
  }

  async function refresh() {
    if (!isTauri()) {
      toast.error(t('about.refreshDesktopOnly'));
      return;
    }
    setBusy(true);
    try {
      const summary = await seedRun();
      toast.success(
        t('about.refreshResult', { inserted: summary.inserted, updated: summary.updated }),
      );
    } catch (error) {
      report(error);
    } finally {
      setBusy(false);
    }
  }

  return (
    <div className="p-8 flex flex-col gap-8 max-w-[720px]">
      <header>
        <h1 className="text-3xl font-extrabold tracking-tight">{t('settings.title')}</h1>
        <p className="mt-1 text-sm text-muted">{t('settings.subtitle')}</p>
      </header>

      <section className="flex flex-col gap-4 rounded-xl border border-border bg-card p-6">
        <h2 className="text-base font-bold">{t('settings.interface')}</h2>

        <div className="flex items-center gap-4">
          <span className="text-sm font-semibold text-muted">{t('about.language')}</span>
          <div className="ml-auto flex gap-2">
            {(['ru', 'en'] as LanguageCode[]).map((code) => (
              <button
                key={code}
                type="button"
                aria-pressed={language === code}
                onClick={() => setLanguage(code)}
                className={cn(
                  'h-8 px-3 rounded-lg border text-sm font-semibold',
                  language === code
                    ? 'border-primary/50 bg-primary-soft text-primary'
                    : 'border-border text-muted hover:text-foreground',
                )}
              >
                {code.toUpperCase()}
              </button>
            ))}
          </div>
        </div>

        <div className="flex items-center gap-4">
          <span className="text-sm font-semibold text-muted">{t('about.theme')}</span>
          <Select
            className="ml-auto"
            ariaLabel={t('about.theme')}
            value={theme}
            onChange={(value) => setTheme(value as ThemeName)}
            options={[
              { value: 'light', label: t('about.themeLight') },
              { value: 'dark', label: t('about.themeDark') },
              { value: 'system', label: t('about.themeSystem') },
            ]}
          />
        </div>

        <button
          type="button"
          role="switch"
          aria-checked={animationsEnabled}
          onClick={() => setAnimationsEnabled(!animationsEnabled)}
          className="flex items-center gap-2 text-sm font-semibold text-muted"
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
      </section>

      <section className="flex flex-col gap-4 rounded-xl border border-border bg-card p-6">
        <h2 className="text-base font-bold">{t('settings.data')}</h2>
        <p className="text-sm text-muted">{t('settings.dataHint')}</p>
        <div className="flex flex-wrap gap-3">
          <button
            type="button"
            disabled={busy}
            onClick={() => void runTransfer('export')}
            className="flex items-center gap-2 h-10 px-4 rounded-lg border border-border bg-background
                       text-sm font-semibold hover:border-primary/40 disabled:opacity-50"
          >
            <Download size={15} />
            {t('settings.export')}
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={() => void runTransfer('import')}
            className="flex items-center gap-2 h-10 px-4 rounded-lg border border-border bg-background
                       text-sm font-semibold hover:border-primary/40 disabled:opacity-50"
          >
            <Upload size={15} />
            {t('settings.import')}
          </button>
          <button
            type="button"
            disabled={busy}
            onClick={() => void refresh()}
            className="flex items-center gap-2 h-10 px-4 rounded-lg border border-border bg-background
                       text-sm font-semibold hover:border-primary/40 disabled:opacity-50"
          >
            <RefreshCw size={15} />
            {t('settings.refresh')}
          </button>
        </div>
      </section>

      <section className="flex flex-col gap-3 rounded-xl border border-border bg-card p-6">
        <h2 className="text-base font-bold">{t('settings.diagnostics')}</h2>
        <p className="text-sm text-muted">{t('settings.logHint')}</p>
        <p className="flex items-center gap-2 text-sm font-mono text-foreground/80 break-all">
          <FolderOpen size={15} className="shrink-0 text-muted" />
          {logs.data ?? t('settings.logUnavailable')}
        </p>
      </section>
    </div>
  );
}
