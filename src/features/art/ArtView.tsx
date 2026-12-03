import { ArrowLeft, Copy, Heart, Pencil, Trash2 } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Link, useNavigate, useParams } from 'react-router-dom';
import { toast } from 'sonner';

import { ArtCard } from '@/components/ArtCard';
import { CopyButton } from '@/components/CopyButton';
import {
  useArt,
  useDeleteArt,
  useReportCopy,
  useSetFavorite,
  useSimilar,
} from '@/hooks/useCatalog';
import { describeError } from '@/lib/errors';
import { formatCount } from '@/lib/format';
import { cn } from '@/lib/utils';

/** Art card: preview, copying, category chips and similar work. */
export function ArtView() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { id } = useParams<{ id: string }>();
  const reportCopy = useReportCopy();
  const setFavorite = useSetFavorite();
  const deleteArt = useDeleteArt();
  const artId = Number(id);

  const art = useArt(artId);
  const similar = useSimilar(artId);
  const current = art.data;

  return (
    <div className="p-8 flex flex-col gap-6">
      <Link
        to="/catalog"
        className="flex items-center gap-2 text-sm font-semibold text-muted hover:text-foreground transition-colors w-fit"
      >
        <ArrowLeft size={15} />
        {t('art.back')}
      </Link>

      {current ? (
        <div className="grid grid-cols-1 lg:grid-cols-[1fr_340px] gap-6">
          <div className="flex flex-col gap-2">
            <div className="rounded-xl border border-border bg-card p-6 overflow-auto max-h-[520px]">
              {/* Selectable on purpose: if the clipboard is locked by another
                  process, the user can still take the text with the mouse. */}
              <pre
                data-testid="art-text"
                className="art-pre text-[13px] text-foreground select-text cursor-text"
                aria-label={t('art.textAria', { lines: current.content.split('\n').length })}
              >
                {current.content}
              </pre>
            </div>
            <p className="text-xs text-muted">{t('art.selectHint')}</p>
          </div>

          <aside className="flex flex-col gap-4">
            <h1 className="text-2xl font-extrabold tracking-tight">{current.title}</h1>

            <div className="flex items-center gap-3 text-muted text-sm font-semibold">
              <span className="flex items-center gap-1.5" title={t('card.copies')}>
                <Copy size={13} className="text-muted/70" aria-hidden />
                <span data-testid="art-copies">
                  {formatCount(current.copies + current.sourceCopies)}
                </span>
              </span>
              <button
                type="button"
                data-testid="art-favorite"
                aria-pressed={current.favorite}
                aria-label={current.favorite ? t('art.unfavorite') : t('art.favorite')}
                onClick={() => setFavorite.mutate({ id: current.id, favorite: !current.favorite })}
                className={cn(
                  'grid place-items-center w-8 h-8 rounded-md hover:bg-primary-soft',
                  current.favorite ? 'text-primary' : 'text-muted hover:text-primary',
                )}
              >
                <Heart size={15} fill={current.favorite ? 'currentColor' : 'none'} />
              </button>
              {current.author && (
                <span className="text-muted/80">
                  {t('art.author')}: {current.author}
                </span>
              )}
            </div>

            {current.origin === 'local' && (
              <div className="flex items-center gap-2">
                <button
                  type="button"
                  onClick={() => navigate(`/add?edit=${current.id}`)}
                  className="flex-1 h-9 flex items-center justify-center gap-2 rounded-lg border border-border
                             bg-card text-sm font-semibold text-muted hover:text-foreground"
                >
                  <Pencil size={14} />
                  {t('art.edit')}
                </button>
                <button
                  type="button"
                  onClick={() => {
                    if (!window.confirm(t('art.deleteConfirm', { title: current.title }))) return;
                    deleteArt.mutate(current.id, {
                      onSuccess: () => {
                        toast.success(t('art.deleted'));
                        navigate('/catalog');
                      },
                      onError: (error: unknown) => {
                        const normalized = describeError(error);
                        toast.error(t(`errors.${normalized.localeCode()}`, normalized.message));
                      },
                    });
                  }}
                  className="flex-1 h-9 flex items-center justify-center gap-2 rounded-lg border border-border
                             bg-card text-sm font-semibold text-muted hover:text-red-500"
                >
                  <Trash2 size={14} />
                  {t('art.delete')}
                </button>
              </div>
            )}

            <CopyButton
              art={current}
              label={t('art.copy')}
              onCopied={() => reportCopy.mutate(current.id)}
              className="w-full h-11 flex items-center justify-center gap-2 rounded-lg bg-primary text-white
                         hover:bg-primary hover:brightness-110"
            >
              <Copy size={16} />
              <span className="text-sm font-bold">{t('art.copy')}</span>
            </CopyButton>

            {current.categories.length > 0 && (
              <div className="flex flex-wrap gap-2">
                {current.categories.map((category) => (
                  <button
                    key={category.id}
                    type="button"
                    onClick={() => navigate(`/catalog?cat=${category.id}`)}
                    className="px-3 h-8 rounded-full bg-primary-soft text-primary text-[12px] font-bold
                               hover:brightness-95 transition"
                  >
                    {category.title}
                  </button>
                ))}
              </div>
            )}
          </aside>
        </div>
      ) : (
        !art.isLoading && (
          <div className="rounded-xl border border-border bg-card/60 p-6 text-sm text-muted">
            <h1 className="text-lg font-extrabold text-foreground">{t('art.notFound')}</h1>
            <p className="mt-1 font-mono">#{id ?? '—'}</p>
          </div>
        )
      )}

      {similar.data && similar.data.length > 0 && (
        <section>
          <h2 className="text-lg font-extrabold mb-4">{t('art.similar')}</h2>
          <div className="grid gap-4 grid-cols-[repeat(auto-fill,minmax(210px,1fr))]">
            {similar.data.map((item) => (
              <ArtCard key={item.id} art={item} />
            ))}
          </div>
        </section>
      )}
    </div>
  );
}
