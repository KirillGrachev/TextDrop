import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';

import { cn } from '@/lib/utils';

interface SelectOption<T extends string> {
  value: T;
  label: string;
}

interface SelectProps<T extends string> {
  value: T;
  options: SelectOption<T>[];
  onChange: (value: T) => void;
  ariaLabel: string;
  className?: string;
}

/**
 * Compact catalog-style select.
 *
 * A native <select> cannot style its dropdown, so the menu is custom but keeps
 * keyboard support (Esc closes, Enter/Space activates the focused option) and
 * closes on an outside click. Options are reachable with Tab like any button.
 */
export function Select<T extends string>({
  value,
  options,
  onChange,
  ariaLabel,
  className,
}: SelectProps<T>) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    function onDown(event: MouseEvent) {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    }
    function onKey(event: KeyboardEvent) {
      if (event.key === 'Escape') {
        setOpen(false);
      }
    }
    document.addEventListener('mousedown', onDown);
    document.addEventListener('keydown', onKey);
    return () => {
      document.removeEventListener('mousedown', onDown);
      document.removeEventListener('keydown', onKey);
    };
  }, []);

  const current = options.find((option) => option.value === value);

  return (
    <div ref={rootRef} className={cn('relative', className)}>
      <button
        type="button"
        aria-label={ariaLabel}
        aria-haspopup="listbox"
        aria-expanded={open}
        onClick={() => setOpen((prev) => !prev)}
        className={cn(
          'h-9 px-3.5 inline-flex items-center gap-2 rounded-lg bg-card border text-sm font-semibold text-foreground',
          'focus:outline-2 focus:outline-primary/60 transition-colors',
          open ? 'border-primary/60' : 'border-border hover:border-primary/40',
        )}
      >
        {current?.label ?? value}
        <ChevronDown size={14} className={cn('transition-transform', open && 'rotate-180')} />
      </button>

      {open && (
        <ul
          role="listbox"
          aria-label={ariaLabel}
          className="absolute right-0 top-full mt-1 min-w-full z-30 rounded-lg border border-border
                     bg-card shadow-xl shadow-foreground/5 py-1 overflow-hidden"
        >
          {options.map((option) => (
            <li key={option.value} role="option" aria-selected={option.value === value}>
              <button
                type="button"
                onClick={() => {
                  onChange(option.value);
                  setOpen(false);
                }}
                className={cn(
                  'w-full px-3.5 h-9 flex items-center justify-between gap-3 text-sm font-semibold text-left',
                  option.value === value
                    ? 'text-primary bg-primary-soft/50'
                    : 'text-foreground hover:bg-background',
                )}
              >
                {option.label}
                {option.value === value && <Check size={14} />}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
