import { useTranslation } from 'react-i18next';

import { appVersion } from '@/api/system';
import { isTauri } from '@/api/backend';
import { Modal } from '@/components/ui/Modal';
import { cn } from '@/lib/utils';
import { useAppStore, type LanguageCode } from '@/store/useAppStore';
import { useQuery } from '@tanstack/react-query';

/** «О программе»: версия, переключатель языка и пара слов о продукте. */
export function AboutModal({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const language = useAppStore((state) => state.language);
  const setLanguage = useAppStore((state) => state.setLanguage);

  // В браузере IPC нет: показываем версию фронта из package-метаданных vite.
  const { data: version } = useQuery({
    queryKey: ['system', 'version'],
    queryFn: appVersion,
    enabled: isTauri(),
    placeholderData: '0.1.0 (web demo)',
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
            {(['ru', 'en'] as LanguageCode[]).map((code) => (
              <button
                key={code}
                type="button"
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

        <div className="text-xs text-muted/80">{t('about.license')} · © Kirill Grachev, 2026</div>
      </div>
    </Modal>
  );
}
