import { ArrowLeft } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { Link, useParams } from 'react-router-dom';

/**
 * Карточка арта: превью, копирование, теги, похожие работы.
 * M0 — заглушка маршрута: данные арта приезжают из базы в M1.
 */
export function ArtView() {
  const { t } = useTranslation();
  const { id } = useParams<{ id: string }>();

  return (
    <div className="p-8 flex flex-col gap-6">
      <Link
        to="/catalog"
        className="flex items-center gap-2 text-sm font-semibold text-muted hover:text-foreground transition-colors w-fit"
      >
        <ArrowLeft size={15} />
        {t('art.back')}
      </Link>

      <div className="rounded-xl border border-border bg-card/60 p-6 text-sm text-muted">
        {t('art.notFound')} <span className="font-mono text-foreground">#{id ?? '—'}</span>
      </div>
    </div>
  );
}
