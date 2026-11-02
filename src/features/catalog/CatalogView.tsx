import { Inbox } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';

/**
 * Каталог: чипы категорий, сортировка и сетка карточек.
 * M0 — каркас и empty-state; выдача из локальной базы приезжает в M1.
 */
export function CatalogView() {
  const { t } = useTranslation();
  const [searchParams] = useSearchParams();
  const query = searchParams.get('q') ?? '';

  return (
    <div className="p-8 flex flex-col gap-6">
      <header>
        <h1 className="text-3xl font-extrabold tracking-tight">{t('catalog.title')}</h1>
        <p className="mt-1 text-sm text-muted">{t('catalog.subtitle')}</p>
        {query && (
          <p className="mt-2 text-sm font-semibold text-primary">
            {t('home.searchPlaceholder')} «{query}»
          </p>
        )}
      </header>

      <div className="flex items-center gap-2 flex-wrap">
        <span className="px-4 h-9 inline-flex items-center rounded-full bg-primary text-white text-sm font-semibold">
          {t('catalog.all')}
        </span>
        <select
          aria-label={t('catalog.sortPopular')}
          defaultValue="popular"
          className="ml-auto h-9 px-3 rounded-lg bg-card border border-border text-sm font-semibold text-foreground
                     focus:outline-2 focus:outline-primary/60"
        >
          <option value="popular">{t('catalog.sortPopular')}</option>
          <option value="new">{t('catalog.sortNew')}</option>
        </select>
      </div>

      <div className="flex flex-col items-center gap-3 rounded-xl border border-border bg-card/60 py-16 text-muted">
        <Inbox size={34} strokeWidth={1.6} />
        <div className="text-base font-bold text-foreground">{t('catalog.empty')}</div>
        <div className="text-sm max-w-[380px] text-center leading-relaxed">{t('catalog.emptyHint')}</div>
      </div>
    </div>
  );
}
