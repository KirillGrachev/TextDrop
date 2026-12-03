import { useTranslation } from 'react-i18next';

import type { CategoryDto } from '@/api/contracts';
import { cn } from '@/lib/utils';

interface CategoryChipsProps {
  categories: CategoryDto[];
  activeId: number | null;
  onSelect: (id: number | null) => void;
}

/** Row of filter chips: "All" plus the catalog categories. */
export function CategoryChips({ categories, activeId, onSelect }: CategoryChipsProps) {
  const { t } = useTranslation();
  return (
    <div className="flex items-center gap-2 flex-wrap">
      <Chip active={activeId === null} onClick={() => onSelect(null)}>
        {t('catalog.all')}
      </Chip>
      {categories.map((category) => (
        <Chip
          key={category.id}
          active={activeId === category.id}
          onClick={() => onSelect(category.id)}
        >
          {category.title}
        </Chip>
      ))}
    </div>
  );
}

function Chip({
  active,
  onClick,
  children,
}: {
  active: boolean;
  onClick: () => void;
  children: React.ReactNode;
}) {
  return (
    <button
      type="button"
      aria-pressed={active}
      onClick={onClick}
      className={cn(
        'px-4 h-9 inline-flex items-center rounded-full text-sm font-semibold transition-colors',
        active
          ? 'bg-primary text-white'
          : 'bg-card text-muted border border-border hover:text-foreground hover:border-primary/40',
      )}
    >
      {children}
    </button>
  );
}
