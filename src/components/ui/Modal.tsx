import { useEffect, type ReactNode } from 'react';
import { X } from 'lucide-react';

import { IconButton } from '@/components/ui/IconButton';

interface ModalProps {
  title: string;
  onClose: () => void;
  children: ReactNode;
  /** Ширина панели: модалки разные (о программе, age-gate), дефолт 420px. */
  width?: number;
}

/**
 * Модальное окно без внешних зависимостей: backdrop + панель, Esc закрывает.
 * Фокус-ловушку и radix-вариант подключаем в M3 вместе с a11y-прогоном.
 */
export function Modal({ title, onClose, children, width = 420 }: ModalProps) {
  useEffect(() => {
    function onKey(event: KeyboardEvent) {
      if (event.key === 'Escape') {
        onClose();
      }
    }
    window.addEventListener('keydown', onKey);
    return () => window.removeEventListener('keydown', onKey);
  }, [onClose]);

  return (
    <div
      className="fixed inset-0 z-50 grid place-items-center bg-foreground/30 backdrop-blur-[2px]"
      onMouseDown={(event) => {
        if (event.target === event.currentTarget) {
          onClose();
        }
      }}
    >
      <div
        role="dialog"
        aria-modal="true"
        aria-label={title}
        style={{ width }}
        className="max-w-[92vw] rounded-xl border border-border bg-card p-5 shadow-2xl"
      >
        <div className="flex items-center justify-between mb-4">
          <h2 className="text-lg font-extrabold text-foreground">{title}</h2>
          <IconButton label="✕" onClick={onClose}>
            <X size={16} />
          </IconButton>
        </div>
        {children}
      </div>
    </div>
  );
}
