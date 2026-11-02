import type { ButtonHTMLAttributes } from 'react';

import { cn } from '@/lib/utils';

interface IconButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  /** Подпись для скринридера и тултипа: иконка без текста обязана её иметь. */
  label: string;
}

/** Квадратная кнопка под иконку: прозрачная, с подсветкой при наведении. */
export function IconButton({ label, className, children, ...rest }: IconButtonProps) {
  return (
    <button
      type="button"
      title={label}
      aria-label={label}
      className={cn(
        'grid place-items-center w-8 h-8 rounded-md text-muted',
        'hover:bg-sidebar-active hover:text-foreground transition-colors',
        'focus-visible:outline-2 focus-visible:outline-primary',
        className,
      )}
      {...rest}
    >
      {children}
    </button>
  );
}
