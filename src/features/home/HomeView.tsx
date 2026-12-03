import { useEffect, useRef, useState, type FormEvent } from 'react';
import { ArrowRight, Search } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';

import { ArtCard } from '@/components/ArtCard';
import { useArtsSearch } from '@/hooks/useCatalog';

/** Home: hero, search (Ctrl+K) and the "Popular" rail from the local database. */
export function HomeView() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const searchRef = useRef<HTMLInputElement>(null);
  const [query, setQuery] = useState('');

  const popular = useArtsSearch({ sort: 'popular', limit: 4 });

  // On Home the shortcut focuses the hero field, as the kbd hint promises.
  // Everywhere else the shell opens the catalog search (see App).
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
        event.preventDefault();
        searchRef.current?.focus();
      }
    }
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, []);

  function onSubmit(event: FormEvent) {
    event.preventDefault();
    const params = query.trim() ? `?q=${encodeURIComponent(query.trim())}` : '';
    navigate(`/catalog${params}`);
  }

  return (
    <div className="p-8 flex flex-col gap-8">
      <section className="flex items-start gap-8">
        <div className="flex-1 min-w-0">
          <h1 className="text-5xl font-extrabold leading-[1.05] tracking-tight">
            {t('home.heroLine1')}
            <br />
            {t('home.heroLine2')} <span className="text-primary">{t('home.heroAccent')}</span>
          </h1>
          <p className="mt-4 text-[0.95rem] text-muted max-w-[420px] leading-relaxed">
            {t('home.subtitle')}
          </p>

          <form onSubmit={onSubmit} className="mt-6 relative max-w-[460px]">
            <Search
              size={17}
              className="absolute left-3.5 top-1/2 -translate-y-1/2 text-muted pointer-events-none"
            />
            <input
              ref={searchRef}
              value={query}
              onChange={(event) => setQuery(event.target.value)}
              placeholder={t('home.searchPlaceholder')}
              className="w-full h-11 pl-10 pr-20 rounded-xl bg-card border border-border text-sm font-medium
                         placeholder:text-muted/70 focus:outline-2 focus:outline-primary/60"
            />
            <kbd
              className="absolute right-3 top-1/2 -translate-y-1/2 px-2 py-0.5 rounded-md
                         bg-background border border-border text-[11px] font-semibold text-muted"
            >
              {t('home.searchHint')}
            </kbd>
          </form>
        </div>

        <pre className="art-pre hidden xl:block text-[15px] text-foreground/80 mt-2" aria-hidden>
          {'  /\\_/\\   ✦\n ( o.o )\n  > ^ <  ✧\n /|   |\\\n(_|   |_)'}
        </pre>
      </section>

      <section>
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-lg font-extrabold">{t('home.popular')}</h2>
          <button
            type="button"
            onClick={() => navigate('/catalog')}
            className="flex items-center gap-1.5 text-sm font-semibold text-primary hover:underline"
          >
            {t('home.seeAll')}
            <ArrowRight size={15} />
          </button>
        </div>

        {popular.data && popular.data.items.length > 0 ? (
          <div className="grid gap-4 grid-cols-[repeat(auto-fill,minmax(210px,1fr))]">
            {popular.data.items.map((art) => (
              <ArtCard key={art.id} art={art} />
            ))}
          </div>
        ) : (
          <div className="rounded-xl border border-border bg-card/60 p-6 text-sm text-muted">
            {t('home.empty')}
          </div>
        )}
      </section>
    </div>
  );
}
