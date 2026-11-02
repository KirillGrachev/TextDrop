import { Loader2, RefreshCw, WifiOff } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { toast } from 'sonner';

import { describeError } from '@/lib/errors';
import { seedRun } from '@/api/seed';
import { useSeedStatus } from '@/hooks/useSeedStatus';

/**
 * Полноэкранный оверлей только для ПЕРВОГО сидирования (каталог пуст).
 * Фоновые прогоны не блокируют работу: поиск идёт по локальной базе,
 * а ошибка повторного сида показывается баннером в каталоге.
 */
export function FirstRunOverlay() {
  const { t } = useTranslation();
  const { status, lastEvent } = useSeedStatus();

  if (!status || status.seeded > 0) {
    return null;
  }

  if (status.state === 'running') {
    return (
      <Shell>
        <Loader2 className="w-11 h-11 text-primary animate-spin" aria-hidden />
        <div className="text-lg font-bold">{t('seed.firstRun')}</div>
        <div className="text-sm text-muted max-w-[420px] text-center leading-relaxed">
          {t('seed.firstRunHint')}
        </div>
        {lastEvent?.fetched != null && (
          <div className="text-sm font-bold text-primary mt-2">
            {t('seed.progress', { count: lastEvent.fetched })}
          </div>
        )}
      </Shell>
    );
  }

  if (status.state === 'error') {
    return (
      <Shell>
        <WifiOff className="w-11 h-11 text-muted" aria-hidden />
        <div className="text-lg font-bold">{t('seed.error')}</div>
        <div className="text-sm text-muted max-w-[420px] text-center leading-relaxed">
          {status.lastError ?? t('seed.errorHint')}
        </div>
        <RetryButton />
      </Shell>
    );
  }

  return null;
}

/** Кнопка повторного сида: общая для оверлея и баннера каталога. */
export function RetryButton() {
  const { t } = useTranslation();
  return (
    <button
      type="button"
      onClick={() => {
        seedRun().catch((error) => toast.error(describeError(error).message));
      }}
      className="mt-4 h-10 px-5 inline-flex items-center gap-2 rounded-lg bg-primary text-white text-sm font-bold
                 hover:brightness-110 transition"
    >
      <RefreshCw size={15} />
      {t('catalog.retrySeed')}
    </button>
  );
}

function Shell({ children }: { children: React.ReactNode }) {
  return (
    <div
      className="absolute inset-0 z-40 bg-background/90 backdrop-blur-sm flex flex-col items-center justify-center gap-3"
      role="status"
      aria-live="polite"
    >
      {children}
    </div>
  );
}
