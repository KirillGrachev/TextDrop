import { Inbox } from 'lucide-react';
import { useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';

import { ArtCard } from '@/components/ArtCard';
import { CategoryChips } from '@/components/CategoryChips';
import { FirstRunOverlay, RetryButton } from '@/components/FirstRunOverlay';
import { NsfwGateModal } from '@/components/NsfwGateModal';
import { useArtsSearch, useCategories } from '@/hooks/useCatalog';
import { useSeedStatus } from '@/hooks/useSeedStatus';
import { cn } from '@/lib/utils';
import { useAppStore } from '@/store/useAppStore';

/** Каталог: чипы категорий, сортировка, NSFW-гейт и сетка карточек из базы. */
export function CatalogView() {
  const { t } = useTranslation();
  const [searchParams] = useSearchParams();
  const query = searchParams.get('q') ?? '';
  const urlCategory = searchParams.get('cat');

  const nsfwUnlocked = useAppStore((state) => state.nsfwUnlocked);
  const [categoryId, setCategoryId] = useState<number | null>(
    urlCategory ? Number.parseInt(urlCategory, 10) || null : null,
  );
  const [sort, setSort] = useState<'popular' | 'new'>('popular');
  const [showNsfw, setShowNsfw] = useState(false);
  const [gateOpen, setGateOpen] = useState(false);

  const { data: categories } = useCategories();
  const { status } = useSeedStatus();
  const page = useArtsSearch({
    query: query || null,
    categoryId,
    sort,
    includeNsfw: showNsfw && nsfwUnlocked ? true : null,
    limit: 48,
  });

  function toggleNsfw() {
    if (!nsfwUnlocked) {
      setGateOpen(true);
      return;
    }
    setShowNsfw((value) => !value);
  }

  return (
    <div className="p-8 flex flex-col gap-6 relative">
      <header className="flex items-start gap-6">
        <div>
          <h1 className="text-3xl font-extrabold tracking-tight">{t('catalog.title')}</h1>
          <p className="mt-1 text-sm text-muted">{t('catalog.subtitle')}</p>
          {query && (
            <p className="mt-2 text-sm font-semibold text-primary">«{query}»</p>
          )}
        </div>
        <label className="ml-auto flex items-center gap-2 text-sm font-semibold text-muted cursor-pointer select-none">
          <span
            role="switch"
            aria-checked={showNsfw}
            tabIndex={0}
            onClick={toggleNsfw}
            onKeyDown={(event) => {
              if (event.key === 'Enter' || event.key === ' ') {
                event.preventDefault();
                toggleNsfw();
              }
            }}
            className={cn(
              'w-10 h-6 rounded-full p-0.5 transition-colors',
              showNsfw ? 'bg-primary' : 'bg-border',
            )}
          >
            <span
              className={cn(
                'block w-5 h-5 rounded-full bg-white shadow transition-transform',
                showNsfw && 'translate-x-4',
              )}
            />
          </span>
          {t('catalog.nsfwShow')}
        </label>
      </header>

      {status?.state === 'error' && status.seeded > 0 && (
        <div className="flex items-center gap-3 rounded-xl border border-border bg-card p-4 text-sm text-muted">
          <span>{status.lastError ?? t('seed.errorHint')}</span>
          <span className="ml-auto">
            <RetryButton />
          </span>
        </div>
      )}

      <div className="flex items-center gap-3 flex-wrap">
        <CategoryChips
          categories={categories ?? []}
          activeId={categoryId}
          onSelect={setCategoryId}
        />
        <select
          aria-label={t('catalog.sortPopular')}
          value={sort}
          onChange={(event) => setSort(event.target.value as 'popular' | 'new')}
          className="ml-auto h-9 px-3 rounded-lg bg-card border border-border text-sm font-semibold text-foreground
                     focus:outline-2 focus:outline-primary/60"
        >
          <option value="popular">{t('catalog.sortPopular')}</option>
          <option value="new">{t('catalog.sortNew')}</option>
        </select>
      </div>

      {page.data && page.data.total > 0 && (
        <div className="text-sm font-semibold text-muted">
          {t('catalog.total', { count: page.data.total })}
        </div>
      )}

      {page.data && page.data.items.length > 0 ? (
        <div className="grid gap-4 grid-cols-[repeat(auto-fill,minmax(210px,1fr))]">
          {page.data.items.map((art) => (
            <ArtCard key={art.id} art={art} />
          ))}
        </div>
      ) : (
        !page.isLoading && (
          <div className="flex flex-col items-center gap-3 rounded-xl border border-border bg-card/60 py-16 text-muted">
            <Inbox size={34} strokeWidth={1.6} />
            <div className="text-base font-bold text-foreground">{t('catalog.empty')}</div>
            <div className="text-sm max-w-[380px] text-center leading-relaxed">
              {t('catalog.emptyHint')}
            </div>
          </div>
        )
      )}

      <FirstRunOverlay />
      {gateOpen && <NsfwGateModal onClose={() => setGateOpen(false)} />}
    </div>
  );
}
