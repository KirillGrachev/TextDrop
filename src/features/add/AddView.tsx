import { useMemo, useState } from 'react';
import { Send } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';
import { toast } from 'sonner';

import { addArt } from '@/api/arts';
import { describeError } from '@/lib/errors';
import { cn } from '@/lib/utils';
import { useCategories } from '@/hooks/useCatalog';

/**
 * Добавление арта: заголовок, редактор с номерами строк, живое превью,
 * категории-чипы и флаг 18+. Запись идёт в локальную базу (команда add_art).
 */
export function AddView() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { data: categories } = useCategories();

  const [title, setTitle] = useState('');
  const [content, setContent] = useState('');
  const [selected, setSelected] = useState<Set<number>>(new Set());
  const [nsfw, setNsfw] = useState(false);
  const [saving, setSaving] = useState(false);

  const lineCount = useMemo(() => Math.max(content.split('\n').length, 5), [content]);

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

  async function submit() {
    setSaving(true);
    try {
      const id = await addArt({
        title,
        content,
        categoryIds: [...selected],
        nsfw,
      });
      toast.success(t('add.success'));
      navigate(`/art/${id}`);
    } catch (error) {
      const normalized = describeError(error);
      toast.error(t(`errors.${normalized.code}`, normalized.message));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="p-8 flex flex-col gap-6">
      <header>
        <h1 className="text-3xl font-extrabold tracking-tight">{t('add.title')}</h1>
        <p className="mt-1 text-sm text-muted">{t('add.subtitle')}</p>
      </header>

      <label className="flex flex-col gap-1.5 text-sm font-semibold text-muted max-w-[460px]">
        {t('add.titleLabel')}
        <input
          value={title}
          onChange={(event) => setTitle(event.target.value)}
          placeholder={t('add.titlePlaceholder')}
          className="h-10 px-3 rounded-lg bg-card border border-border text-sm font-medium text-foreground
                     placeholder:text-muted/60 focus:outline-2 focus:outline-primary/60"
        />
      </label>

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
          <pre className="art-pre text-[12px] text-foreground/80 overflow-auto max-h-[220px]">
            {content || '  /\\_/\\\n ( • ᴥ • )\n  /|   |\\'}
          </pre>
        </aside>
      </div>

      <div className="flex flex-col gap-3">
        <span className="text-sm font-semibold text-muted">{t('add.categories')}</span>
        <div className="flex flex-wrap gap-2">
          {(categories ?? []).map((category) => (
            <button
              key={category.id}
              type="button"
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
      </div>

      <div className="flex items-center gap-4">
        <label className="flex items-center gap-2 text-sm font-semibold text-muted cursor-pointer select-none">
          <input
            type="checkbox"
            checked={nsfw}
            onChange={(event) => setNsfw(event.target.checked)}
            className="w-4 h-4 accent-[#2f6bff]"
          />
          {t('add.nsfw')}
        </label>

        <button
          type="button"
          disabled={saving || !title.trim() || !content.trim()}
          onClick={() => void submit()}
          className="ml-auto h-11 px-5 inline-flex items-center gap-2 rounded-lg bg-primary text-white
                     text-sm font-bold hover:brightness-110 active:brightness-95 transition
                     disabled:opacity-50 disabled:pointer-events-none"
        >
          <Send size={16} />
          {t('add.submit')}
        </button>
      </div>
    </div>
  );
}
