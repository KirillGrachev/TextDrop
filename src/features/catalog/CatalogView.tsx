import { ChevronLeft, ChevronRight, Heart, Inbox, Search, X } from 'lucide-react';
import { useEffect, useMemo, useRef, useState } from 'react';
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

/** Positive integer from the URL, or null: a malformed filter is ignored. */
function positiveInt(raw: string | null): number | null {
  if (raw == null) return null;
  const value = Number(raw);
  return Number.isInteger(value) && value > 0 ? value : null;
}

const SORTS: SortOrder[] = ['popular', 'new', 'title'];

/**
 * Catalog: search, category chips, ordering, favourites/mine filters, the NSFW
 * gate and a paginated grid.
 *
 * Every filter lives in the URL, including the page and the ordering: leaving
 * the screen and coming back used to reset them because they were component
 * state. The page index is derived, not stored, so a filter change cannot
 * produce one extra request with a stale offset.
 */
export function CatalogView() {
  const { t } = useTranslation();
  const [searchParams, setSearchParams] = useSearchParams();
  const searchRef = useRef<HTMLInputElement>(null);
  const debounce = useRef<number | undefined>(undefined);

  const query = searchParams.get('q') ?? '';
  const author = searchParams.get('author') ?? '';
  const categoryId = positiveInt(searchParams.get('cat'));
  const page = Math.max(0, (positiveInt(searchParams.get('page')) ?? 1) - 1);
  const sortParam = searchParams.get('sort');
  const sort: SortOrder = SORTS.includes(sortParam as SortOrder)
    ? (sortParam as SortOrder)
    : 'popular';
  const favoritesOnly = searchParams.get('fav') === '1';
  const mineOnly = searchParams.get('mine') === '1';
  const showNsfw = searchParams.get('nsfw') === '1';

  const nsfwUnlocked = useAppStore((state) => state.nsfwUnlocked);
  const searchFocusPending = useAppStore((state) => state.searchFocusPending);
  const clearSearchFocus = useAppStore((state) => state.clearSearchFocus);
  const [gateOpen, setGateOpen] = useState(false);
  const [draftQuery, setDraftQuery] = useState(query);
  const [draftAuthor, setDraftAuthor] = useState(author);

  const { data: categories } = useCategories();
  const { status } = useSeedStatus();

  // Ctrl/Cmd+K asks for the search field; the request is consumed here so a
  // later visit to the catalog does not steal focus again.
  useEffect(() => {
    if (!searchFocusPending) return;
    searchRef.current?.focus();
    searchRef.current?.select();
    clearSearchFocus();
  }, [searchFocusPending, clearSearchFocus]);
  const effectiveNsfw = showNsfw && nsfwUnlocked;
  const params = useMemo(
    () => ({
      query: query || null,
      author: author || null,
      categoryId,
      sort,
      origin: mineOnly ? ('local' as const) : null,
      favorite: favoritesOnly ? true : null,
      includeNsfw: effectiveNsfw ? true : null,
      limit: PAGE_SIZE,
      offset: page * PAGE_SIZE,
    }),
    [query, author, categoryId, sort, mineOnly, favoritesOnly, effectiveNsfw, page],
  );
  const result = useArtsSearch(params);

  /**
   * Merge a filter change into the URL; null removes the parameter. The
   * functional updater keeps a debounced write from clobbering a filter that
   * changed while the timer was running.
   */
  function patch(next: Record<string, string | null>) {
    setSearchParams(
      (previous) => {
        const merged = new URLSearchParams(previous);
        for (const [key, value] of Object.entries(next)) {
          if (value == null || value === '') merged.delete(key);
          else merged.set(key, value);
        }
        return merged;
      },
      { replace: true },
    );
  }

  /** Typing updates the URL after a pause, so every keystroke is not a query. */
  function debounced(key: 'q' | 'author', value: string) {
    window.clearTimeout(debounce.current);
    debounce.current = window.setTimeout(() => patch({ [key]: value || null, page: null }), 250);
  }

  function toggleNsfw() {
    if (!nsfwUnlocked) {
      setGateOpen(true);
      return;
    }
    patch({ nsfw: showNsfw ? null : '1', page: null });
  }

  const items = result.data?.items ?? [];
  const total = result.data?.total ?? 0;
  const pageCount = Math.max(1, Math.ceil(total / PAGE_SIZE));
  const current = Math.min(page, pageCount - 1);
  const from = total === 0 ? 0 : current * PAGE_SIZE + 1;
  const to = total === 0 ? 0 : current * PAGE_SIZE + items.length;
  const filtered = Boolean(query || author || categoryId || favoritesOnly || mineOnly);

  return (
    <div className="p-8 flex flex-col gap-6 relative">
      <header className="flex items-start gap-6">
        <div>
          <h1 className="text-3xl font-extrabold tracking-tight">{t('catalog.title')}</h1>
          <p className="mt-1 text-sm text-muted">{t('catalog.subtitle')}</p>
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
        <div className="relative flex-1 min-w-[240px]">
          <Search
            size={16}
            className="absolute left-3 top-1/2 -translate-y-1/2 text-muted pointer-events-none"
          />
          <input
            ref={searchRef}
            data-testid="catalog-search"
            value={draftQuery}
            onChange={(event) => {
              setDraftQuery(event.target.value);
              debounced('q', event.target.value);
            }}
            placeholder={t('catalog.searchPlaceholder')}
            aria-label={t('catalog.searchAria')}
            className="w-full h-10 pl-9 pr-9 rounded-xl bg-card border border-border text-sm font-medium
                       placeholder:text-muted/70 focus:outline-2 focus:outline-primary/60"
          />
          {draftQuery && (
            <button
              type="button"
              aria-label={t('common.clear')}
              onClick={() => {
                setDraftQuery('');
                patch({ q: null, page: null });
              }}
              className="absolute right-2 top-1/2 -translate-y-1/2 text-muted hover:text-foreground"
            >
              <X size={14} />
            </button>
          )}
        </div>
        <input
          value={draftAuthor}
          onChange={(event) => {
            setDraftAuthor(event.target.value);
            debounced('author', event.target.value);
          }}
          placeholder={t('catalog.authorPlaceholder')}
          aria-label={t('catalog.authorFilter')}
          className="h-10 w-[180px] px-3 rounded-xl bg-card border border-border text-sm font-medium
                     placeholder:text-muted/70 focus:outline-2 focus:outline-primary/60"
        />
        <Select
          ariaLabel={t('catalog.sortAria')}
          value={sort}
          onChange={(value) => patch({ sort: value === 'popular' ? null : value, page: null })}
          options={[
            { value: 'popular', label: t('catalog.sortPopular') },
            { value: 'new', label: t('catalog.sortNew') },
            { value: 'title', label: t('catalog.sortTitle') },
          ]}
        />
      </div>

      <div className="flex items-center gap-3 flex-wrap">
        <CategoryChips
          categories={categories ?? []}
          activeId={categoryId}
          onSelect={(id) => patch({ cat: id == null ? null : String(id), page: null })}
        />
        <button
          type="button"
          aria-pressed={favoritesOnly}
          onClick={() => patch({ fav: favoritesOnly ? null : '1', page: null })}
          className={cn(
            'ml-auto flex items-center gap-1.5 h-8 px-3 rounded-lg border text-sm font-semibold',
            favoritesOnly
              ? 'border-primary/50 bg-primary-soft text-primary'
              : 'border-border bg-card text-muted hover:text-foreground',
          )}
        >
          <Heart size={13} />
          {t('catalog.favoritesOnly')}
        </button>
        <button
          type="button"
          aria-pressed={mineOnly}
          onClick={() => patch({ mine: mineOnly ? null : '1', page: null })}
          className={cn(
            'h-8 px-3 rounded-lg border text-sm font-semibold',
            mineOnly
              ? 'border-primary/50 bg-primary-soft text-primary'
              : 'border-border bg-card text-muted hover:text-foreground',
          )}
        >
          {t('catalog.mineOnly')}
        </button>
        {filtered && (
          <button
            type="button"
            onClick={() => {
              setDraftQuery('');
              setDraftAuthor('');
              setSearchParams(new URLSearchParams(), { replace: true });
            }}
            className="h-8 px-3 rounded-lg text-sm font-semibold text-muted hover:text-foreground"
          >
            {t('catalog.resetFilters')}
          </button>
        )}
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
            onClick={() => patch({ page: current === 0 ? null : String(current) })}
            disabled={current === 0}
            aria-label={t('catalog.prevPage')}
            className="h-9 w-9 grid place-items-center rounded-lg border border-border bg-card text-muted
                       hover:border-primary/40 disabled:opacity-40 disabled:pointer-events-none"
          >
            <ChevronLeft size={16} />
          </button>
          <span className="text-sm font-semibold text-muted" data-testid="catalog-page">
            {t('catalog.page', { page: current + 1, pages: pageCount })}
          </span>
          <button
            type="button"
            onClick={() => patch({ page: String(current + 2) })}
            disabled={current >= pageCount - 1}
            aria-label={t('catalog.nextPage')}
            className="h-9 w-9 grid place-items-center rounded-lg border border-border bg-card text-muted
                       hover:border-primary/40 disabled:opacity-40 disabled:pointer-events-none"
          >
            <ChevronRight size={16} />
          </button>
        </nav>
      )}

      {gateOpen && (
        <NsfwGateModal
          onClose={() => setGateOpen(false)}
          onUnlocked={() => patch({ nsfw: '1', page: null })}
        />
      )}
    </div>
  );
}
