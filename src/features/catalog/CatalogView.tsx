import { ChevronLeft, ChevronRight, Inbox } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTranslation } from 'react-i18next';
import { useSearchParams } from 'react-router-dom';

import { ArtCard } from '@/components/ArtCard';
import { CategoryChips } from '@/components/CategoryChips';
import { RetryButton } from '@/components/FirstRunOverlay';
import { NsfwGateModal } from '@/components/NsfwGateModal';
import { Select } from '@/components/ui/Select';
import { PAGE_SIZE, type SortOrder } from '@/api/contracts';
import { useArtsSearch, useCategories } from '@/hooks/useCatalog';
import { useSeedStatus } from '@/hooks/useSeedStatus';
import { cn } from '@/lib/utils';
import { useAppStore } from '@/store/useAppStore';

/** Parse a category id from the URL, rejecting anything that is not a positive integer. */
function parseCategory(raw: string | null): number | null {
  if (raw == null) return null;
  const value = Number(raw);
  return Number.isInteger(value) && value > 0 ? value : null;
}

/**
 * Catalog: category chips, ordering, the NSFW gate and a paginated grid.
 *
 * Filters live in the URL so a category chip on an art card actually changes
 * the listing: the id used to be read once into `useState`, so navigating from
 * `/art/7` to `/catalog?cat=3` while the catalog was already mounted kept the
 * old filter.
 */
export function CatalogView() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const query = searchParams.get('q') ?? '';
  const categoryId = parseCategory(searchParams.get('cat'));

  const nsfwUnlocked = useAppStore((state) => state.nsfwUnlocked);
  const [sort, setSort] = useState<SortOrder>('popular');
  const [showNsfw, setShowNsfw] = useState(false);
  const [gateOpen, setGateOpen] = useState(false);
  const [page, setPage] = useState(0);

  const { data: categories } = useCategories();
  const { status } = useSeedStatus();
  const effectiveNsfw = showNsfw && nsfwUnlocked;
  const result = useArtsSearch({
    query: query || null,
    categoryId,
    sort,
    includeNsfw: effectiveNsfw ? true : null,
    limit: PAGE_SIZE,
    offset: page * PAGE_SIZE,
  });

  // Any filter change invalidates the current page index.
  useEffect(() => {
    setPage(0);
  }, [query, categoryId, sort, effectiveNsfw]);

  function selectCategory(id: number | null) {
    const next = new URLSearchParams(searchParams);
    if (id == null) {
      next.delete('cat');
    } else {
      next.set('cat', String(id));
    }
    setSearchParams(next, { replace: true });
  }

  function toggleNsfw() {
    if (!nsfwUnlocked) {
      setGateOpen(true);
      return;
    }
    setShowNsfw((value) => !value);
  }

  const items = result.data?.items ?? [];
  const total = result.data?.total ?? 0;
  const pageCount = Math.max(1, Math.ceil(total / PAGE_SIZE));
  const from = total === 0 ? 0 : page * PAGE_SIZE + 1;
  const to = page * PAGE_SIZE + items.length;

  return (
    <div className="p-8 flex flex-col gap-6 relative">
      <header className="flex items-start gap-6">
        <div>
          <h1 className="text-3xl font-extrabold tracking-tight">{t('catalog.title')}</h1>
          <p className="mt-1 text-sm text-muted">{t('catalog.subtitle')}</p>
          {query && <p className="mt-2 text-sm font-semibold text-primary">«{query}»</p>}
        </div>
        <button
          type="button"
          role="switch"
          aria-checked={showNsfw}
          onClick={toggleNsfw}
          className="ml-auto flex items-center gap-2 text-sm font-semibold text-muted select-none"
        >
          <span
            aria-hidden
            className={cn(
              'w-10 h-6 rounded-full p-0.5 transition-colors',
              showNsfw ? 'bg-primary' : 'bg-border',
            )}
          >
            <span
              className={cn(
                'block w-5 h-5 rounded-full bg-card shadow transition-transform',
                showNsfw && 'translate-x-4',
              )}
            />
          </span>
          {t('catalog.nsfwShow')}
        </button>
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
          onSelect={selectCategory}
        />
        <Select
          ariaLabel={t('catalog.sortAria')}
          value={sort}
          onChange={setSort}
          options={[
            { value: 'popular', label: t('catalog.sortPopular') },
            { value: 'new', label: t('catalog.sortNew') },
          ]}
          className="ml-auto"
        />
      </div>

      {total > 0 && (
        <div className="text-sm font-semibold text-muted" data-testid="catalog-range">
          {t('catalog.range', { from, to, total })}
        </div>
      )}

      {items.length > 0 ? (
        <div className="grid gap-4 grid-cols-[repeat(auto-fill,minmax(210px,1fr))]">
          {items.map((art) => (
            <ArtCard key={art.id} art={art} />
          ))}
        </div>
      ) : (
        !result.isLoading && (
          <div className="flex flex-col items-center gap-3 rounded-xl border border-border bg-card/60 py-16 text-muted">
            <Inbox size={34} strokeWidth={1.6} />
            <div className="text-base font-bold text-foreground">{t('catalog.empty')}</div>
            <div className="text-sm max-w-[380px] text-center leading-relaxed">
              {t('catalog.emptyHint')}
            </div>
          </div>
        )
      )}

      {pageCount > 1 && (
        <nav
          className="flex items-center justify-center gap-3"
          aria-label={t('catalog.pagination')}
        >
          <button
            type="button"
            onClick={() => setPage((value) => Math.max(0, value - 1))}
            disabled={page === 0}
            aria-label={t('catalog.prevPage')}
            className="h-9 w-9 grid place-items-center rounded-lg border border-border bg-card text-muted
                       hover:border-primary/40 disabled:opacity-40 disabled:pointer-events-none"
          >
            <ChevronLeft size={16} />
          </button>
          <span className="text-sm font-semibold text-muted" data-testid="catalog-page">
            {t('catalog.page', { page: page + 1, pages: pageCount })}
          </span>
          <button
            type="button"
            onClick={() => setPage((value) => Math.min(pageCount - 1, value + 1))}
            disabled={page >= pageCount - 1}
            aria-label={t('catalog.nextPage')}
            className="h-9 w-9 grid place-items-center rounded-lg border border-border bg-card text-muted
                       hover:border-primary/40 disabled:opacity-40 disabled:pointer-events-none"
          >
            <ChevronRight size={16} />
          </button>
        </nav>
      )}

      {gateOpen && (
        <NsfwGateModal onClose={() => setGateOpen(false)} onUnlocked={() => setShowNsfw(true)} />
      )}
    </div>
  );
}
