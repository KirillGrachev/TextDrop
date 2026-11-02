import { useMemo, useState } from 'react';
import { Send } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { toast } from 'sonner';

/**
 * Добавление арта: редактор с номерами строк и живое превью.
 * Сохранение в локальную базу — M1; сейчас редактор и превью полностью рабочие,
 * а отправка честно сообщает о готовности функции (тост), не имитируя запись.
 */
export function AddView() {
  const { t } = useTranslation();
  const [content, setContent] = useState('');

  const lineCount = useMemo(() => Math.max(content.split('\n').length, 5), [content]);

  return (
    <div className="p-8 flex flex-col gap-6">
      <header>
        <h1 className="text-3xl font-extrabold tracking-tight">{t('add.title')}</h1>
        <p className="mt-1 text-sm text-muted">{t('add.subtitle')}</p>
      </header>

      <div className="grid grid-cols-1 lg:grid-cols-[1fr_360px] gap-6">
        <div className="flex rounded-xl border border-border bg-card overflow-hidden min-h-[280px]">
          <div
            aria-hidden
            className="py-3 px-2.5 bg-background border-r border-border text-right text-[12px]
                       leading-[1.5] text-muted/70 font-mono select-none"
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

      <div className="flex items-center gap-4">
        <label className="flex flex-col gap-1.5 text-sm font-semibold text-muted w-[240px]">
          {t('add.category')}
          <select
            disabled
            className="h-10 px-3 rounded-lg bg-card border border-border text-sm font-semibold
                       text-foreground disabled:opacity-60 focus:outline-2 focus:outline-primary/60"
          >
            <option>—</option>
          </select>
        </label>

        <button
          type="button"
          onClick={() => toast.info(t('add.wip'))}
          className="ml-auto h-11 px-5 inline-flex items-center gap-2 rounded-lg bg-primary text-white
                     text-sm font-bold hover:brightness-110 active:brightness-95 transition"
        >
          <Send size={16} />
          {t('add.submit')}
        </button>
      </div>
    </div>
  );
}
