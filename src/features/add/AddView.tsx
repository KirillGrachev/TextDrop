import { useEffect, useMemo, useState } from 'react';
import { useQueryClient } from '@tanstack/react-query';
import { Plus, Send } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useNavigate, useSearchParams } from 'react-router-dom';
import { toast } from 'sonner';

import { addArt, findDuplicate, getArt } from '@/api/arts';
import { createCategory } from '@/api/categories';
import { useCategories, useUpdateArt, catalogKeys } from '@/hooks/useCatalog';
import { toGamePayload } from '@/lib/artPayload';
import { describeError } from '@/lib/errors';
import { cn } from '@/lib/utils';

/** Limits mirrored from `db::write`; the form shows them before a submit. */
const MAX_TITLE_CHARS = 120;
const MAX_CONTENT_CHARS = 20_000;
/** VALORANT truncates a long chat line; warn instead of failing silently. */
const CHAT_WARN_CHARS = 500;
const DRAFT_KEY = 'textdrop-add-draft';

/**
 * Add or edit an art: title, editor with line numbers, live preview, category
 * chips with inline creation, and the 18+ flag. The write goes to the local
 * database through `add_art` / `update_art`; there is no server.
 *
 * `?edit=<id>` opens the same form on an existing work of the user. A new art
 * is kept as a draft in local storage, so a closed window loses nothing.
 */
export function AddView() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const queryClient = useQueryClient();
  const { data: categories } = useCategories();
  const updateMutation = useUpdateArt();
  const [searchParams] = useSearchParams();
  const editId = Number(searchParams.get('edit'));
  const editing = Number.isInteger(editId) && editId > 0;

  const [title, setTitle] = useState('');
  const [content, setContent] = useState('');
  const [duplicateId, setDuplicateId] = useState<number | null>(null);
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [nsfw, setNsfw] = useState(false);
  const [saving, setSaving] = useState(false);
  const [newCategory, setNewCategory] = useState('');
  const [hasDraft, setHasDraft] = useState(false);

  const lineCount = useMemo(() => Math.max(content.split('\n').length, 5), [content]);
  const titleLength = [...title].length;
  const contentLength = [...content].length;
  const chatLength = useMemo(() => [...toGamePayload(content)].length, [content]);
  const tooLong = titleLength > MAX_TITLE_CHARS || contentLength > MAX_CONTENT_CHARS;

  // Editing loads the work; a new art restores the draft, if any.
  useEffect(() => {
    let cancelled = false;
    if (editing) {
      void getArt(editId)
        .then((art) => {
          if (cancelled) return;
          setTitle(art.title);
          setContent(art.content);
          setNsfw(art.nsfw);
          setSelected(new Set(art.categories.map((category) => category.id)));
        })
        .catch(() => undefined);
      return () => {
        cancelled = true;
      };
    }
    try {
      const raw = window.localStorage.getItem(DRAFT_KEY);
      if (raw) {
        const draft = JSON.parse(raw) as { title?: string; content?: string };
        if (draft.title || draft.content) {
          setTitle(draft.title ?? '');
          setContent(draft.content ?? '');
          setHasDraft(true);
        }
      }
    } catch {
      // A malformed draft is not worth an error screen.
    }
    return () => {
      cancelled = true;
    };
  }, [editing, editId]);

  // Keep the draft and the duplicate probe off the keystroke path.
  useEffect(() => {
    if (editing) return;
    const timer = window.setTimeout(() => {
      try {
        window.localStorage.setItem(DRAFT_KEY, JSON.stringify({ title, content }));
      } catch {
        // Private mode or a full quota: the form still works.
      }
    }, 400);
    return () => window.clearTimeout(timer);
  }, [title, content, editing]);

  useEffect(() => {
    if (!content.trim()) {
      setDuplicateId(null);
      return;
    }
    let cancelled = false;
    const timer = window.setTimeout(() => {
      void findDuplicate(content)
        .then((id) => {
          if (!cancelled) setDuplicateId(id != null && id !== editId ? id : null);
        })
        .catch(() => undefined);
    }, 400);
    return () => {
      cancelled = true;
      window.clearTimeout(timer);
    };
  }, [content, editId]);

  function toggleCategory(id: number) {
    setSelected((previous) => {
      const next = new Set(previous);
      if (next.has(id)) {
        next.delete(id);
      } else {
        next.add(id);
      }
      return next;
    });
  }

  /** Create a category and select it immediately: one click, visible result. */
  async function createCategoryFromInput() {
    const name = newCategory.trim();
    if (!name) {
      return;
    }
    try {
      const category = await createCategory(name);
      await queryClient.invalidateQueries({ queryKey: catalogKeys.categories });
      setSelected((previous) => new Set(previous).add(category.id));
      setNewCategory('');
    } catch (error) {
      const normalized = describeError(error);
      toast.error(t(`errors.${normalized.localeCode()}`, normalized.message));
    }
  }

  /** Forget the stored draft: after a save, or on the user's request. */
  function clearDraft() {
    try {
      window.localStorage.removeItem(DRAFT_KEY);
    } catch {
      // Nothing to clean up when storage is unavailable.
    }
    setHasDraft(false);
  }

  function discardDraft() {
    clearDraft();
    setTitle('');
    setContent('');
    setSelected(new Set());
    setNsfw(false);
  }

  async function submit() {
    if (tooLong) {
      return;
    }
    setSaving(true);
    try {
      const input = { title, content, categoryIds: [...selected], nsfw };
      if (editing) {
        await updateMutation.mutateAsync({ id: editId, input });
        toast.success(t('art.updated'));
        navigate(`/art/${editId}`);
      } else {
        const id = await addArt(input);
        await queryClient.invalidateQueries({ queryKey: catalogKeys.searchRoot });
        clearDraft();
        toast.success(t('add.success'));
        navigate(`/art/${id}`);
      }
    } catch (error) {
      const normalized = describeError(error);
      toast.error(t(`errors.${normalized.localeCode()}`, normalized.message));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="p-8 flex flex-col gap-6">
      <header className="flex items-start gap-4">
        <div>
          <h1 className="text-3xl font-extrabold tracking-tight">
            {editing ? t('add.editTitle') : t('add.title')}
          </h1>
          <p className="mt-1 text-sm text-muted">{t('add.subtitle')}</p>
        </div>
        {!editing && hasDraft ? (
          <button
            type="button"
            onClick={discardDraft}
            className="ml-auto h-9 px-3 rounded-lg bg-card border border-border text-sm font-semibold
                       text-muted hover:border-primary/40 transition-colors"
          >
            {t('add.draftClear')}
          </button>
        ) : null}
      </header>

      <div className="flex flex-col gap-1.5 max-w-[460px]">
        <label className="flex flex-col gap-1.5 text-sm font-semibold text-muted">
          {t('add.titleLabel')}
          <input
            value={title}
            onChange={(event) => setTitle(event.target.value)}
            placeholder={t('add.titlePlaceholder')}
            aria-invalid={titleLength > MAX_TITLE_CHARS}
            className="h-10 px-3 rounded-lg bg-card border border-border text-sm font-medium text-foreground
                       placeholder:text-muted/60 focus:outline-2 focus:outline-primary/60"
          />
        </label>
        <span
          data-testid="add-title-count"
          className={cn(
            'text-xs font-medium',
            titleLength > MAX_TITLE_CHARS ? 'text-red-500' : 'text-muted/70',
          )}
        >
          {t('add.titleCount', { count: titleLength, max: MAX_TITLE_CHARS })}
        </span>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-[1fr_360px] gap-6">
        <div className="flex rounded-xl border border-border bg-card overflow-hidden min-h-[280px]">
          <div
            aria-hidden
            className="py-3 px-2.5 bg-background border-r border-border text-right text-[12px]
                       leading-[1.5] text-muted/70 font-mono select-none overflow-hidden"
          >
            {Array.from({ length: lineCount }, (_, index) => (
              <div key={index}>{index + 1}</div>
            ))}
          </div>
          <textarea
            value={content}
            onChange={(event) => setContent(event.target.value)}
            placeholder={t('add.placeholder')}
            spellCheck={false}
            className="flex-1 p-3 art-pre text-[13px] bg-transparent resize-y min-h-[280px]
                       placeholder:font-sans placeholder:text-muted/60 focus:outline-none"
          />
        </div>

        <aside className="rounded-xl border border-border bg-background/60 p-4">
          <div className="text-sm font-bold mb-3">{t('add.preview')}</div>
          {content.trim() ? (
            <pre className="art-pre text-[12px] text-foreground/80 overflow-auto max-h-[220px]">
              {content}
            </pre>
          ) : (
            <div className="text-sm text-muted/70 leading-relaxed">{t('add.previewEmpty')}</div>
          )}
        </aside>
      </div>

      <div className="flex flex-wrap items-center gap-x-4 gap-y-2 text-xs font-medium">
        <span
          data-testid="add-content-count"
          className={cn(contentLength > MAX_CONTENT_CHARS ? 'text-red-500' : 'text-muted/70')}
        >
          {t('add.contentCount', { count: contentLength, max: MAX_CONTENT_CHARS })}
        </span>
        {chatLength > CHAT_WARN_CHARS ? (
          <span data-testid="add-chat-warning" className="text-amber-500">
            {t('add.chatLength', { count: chatLength })}
          </span>
        ) : null}
      </div>

      {duplicateId !== null ? (
        <div
          data-testid="add-duplicate"
          className="flex items-center gap-3 rounded-xl border border-amber-500/40 bg-amber-500/10 px-4 py-3 text-sm"
        >
          <span className="font-semibold">{t('add.duplicate')}</span>
          <button
            type="button"
            onClick={() => navigate(`/art/${duplicateId}`)}
            className="ml-auto h-8 px-3 rounded-lg bg-card border border-border font-semibold
                       hover:border-primary/40 transition-colors"
          >
            {t('add.duplicateOpen')}
          </button>
        </div>
      ) : null}

      <div className="flex flex-col gap-3">
        <span className="text-sm font-semibold text-muted">{t('add.categories')}</span>
        <div className="flex flex-wrap gap-2">
          {(categories ?? []).map((category) => (
            <button
              key={category.id}
              type="button"
              aria-pressed={selected.has(category.id)}
              onClick={() => toggleCategory(category.id)}
              className={cn(
                'px-4 h-9 rounded-full text-sm font-semibold transition-colors',
                selected.has(category.id)
                  ? 'bg-primary text-white'
                  : 'bg-card text-muted border border-border hover:border-primary/40',
              )}
            >
              {category.title}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2 max-w-[460px]">
          <input
            value={newCategory}
            onChange={(event) => setNewCategory(event.target.value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter') {
                event.preventDefault();
                void createCategoryFromInput();
              }
            }}
            placeholder={t('add.categoryPlaceholder')}
            className="flex-1 h-9 px-3 rounded-lg bg-card border border-border text-sm font-medium text-foreground
                       placeholder:text-muted/60 focus:outline-2 focus:outline-primary/60"
          />
          <button
            type="button"
            onClick={() => void createCategoryFromInput()}
            disabled={!newCategory.trim()}
            className="h-9 px-4 inline-flex items-center gap-1.5 rounded-lg bg-primary-soft text-primary
                       text-sm font-bold hover:brightness-95 transition disabled:opacity-50 disabled:pointer-events-none"
          >
            <Plus size={15} />
            {t('add.createCategory')}
          </button>
        </div>
      </div>

      <div className="flex items-center gap-4">
        <label className="flex items-center gap-2 text-sm font-semibold text-muted cursor-pointer select-none">
          <span
            role="switch"
            aria-checked={nsfw}
            tabIndex={0}
            onClick={() => setNsfw((value) => !value)}
            onKeyDown={(event) => {
              if (event.key === 'Enter' || event.key === ' ') {
                event.preventDefault();
                setNsfw((value) => !value);
              }
            }}
            className={cn(
              'w-10 h-6 rounded-full p-0.5 transition-colors',
              nsfw ? 'bg-primary' : 'bg-border',
            )}
          >
            <span
              className={cn(
                'block w-5 h-5 rounded-full bg-white shadow transition-transform',
                nsfw && 'translate-x-4',
              )}
            />
          </span>
          {t('add.nsfw')}
        </label>

        <button
          type="button"
          disabled={saving || tooLong || !title.trim() || !content.trim()}
          onClick={() => void submit()}
          className="ml-auto h-11 px-5 inline-flex items-center gap-2 rounded-lg bg-primary text-white
                     text-sm font-bold hover:brightness-110 active:brightness-95 transition
                     disabled:opacity-50 disabled:pointer-events-none"
        >
          <Send size={16} />
          {editing ? t('add.save') : t('add.submit')}
        </button>
      </div>
    </div>
  );
}
