import { Home, Info, LayoutGrid, Plus, Settings } from 'lucide-react';
import { NavLink } from 'react-router-dom';
import { useTranslation } from 'react-i18next';

import { cn } from '@/lib/utils';
import { useAppStore } from '@/store/useAppStore';

interface NavItem {
  to: string;
  key: 'home' | 'catalog' | 'add' | 'settings';
  icon: typeof Home;
  end?: boolean;
}

const NAV_ITEMS: NavItem[] = [
  { to: '/', key: 'home', icon: Home, end: true },
  { to: '/catalog', key: 'catalog', icon: LayoutGrid },
  { to: '/add', key: 'add', icon: Plus },
  { to: '/settings', key: 'settings', icon: Settings },
];

/** Screen navigation plus the About entry at the bottom of the column. */
export function Sidebar() {
  const { t } = useTranslation();
  const setAboutOpen = useAppStore((state) => state.setAboutOpen);

  return (
    <nav className="w-[210px] shrink-0 flex flex-col gap-1 p-3 bg-sidebar border-r border-border/60">
      {NAV_ITEMS.map(({ to, key, icon: Icon, end }) => (
        <NavLink
          key={to}
          to={to}
          end={end}
          className={({ isActive }) =>
            cn(
              'flex items-center gap-3 h-10 px-3 rounded-lg text-sm font-semibold transition-colors',
              isActive
                ? 'bg-sidebar-active text-primary'
                : 'text-muted hover:bg-sidebar-active/60 hover:text-foreground',
            )
          }
        >
          <Icon size={17} strokeWidth={2.2} />
          <span>{t(`nav.${key}`)}</span>
        </NavLink>
      ))}

      <button
        type="button"
        onClick={() => setAboutOpen(true)}
        className="mt-auto flex items-center gap-3 h-10 px-3 rounded-lg text-sm font-semibold text-muted hover:bg-sidebar-active/60 hover:text-foreground transition-colors"
      >
        <Info size={17} strokeWidth={2.2} />
        <span>{t('nav.about')}</span>
      </button>
    </nav>
  );
}
