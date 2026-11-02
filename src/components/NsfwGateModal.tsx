import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Modal } from '@/components/ui/Modal';
import { useAppStore } from '@/store/useAppStore';

/**
 * Age-gate раздела 18+: тумблер NSFW открывает эту модалку, подтверждение
 * возраста >= 18 персистится в сторе. Ошибка не закрывает модалку.
 */
export function NsfwGateModal({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const unlockNsfw = useAppStore((state) => state.unlockNsfw);
  const [age, setAge] = useState('');
  const [error, setError] = useState(false);

  function confirm() {
    const parsed = Number.parseInt(age, 10);
    if (!unlockNsfw(parsed)) {
      setError(true);
      return;
    }
    onClose();
  }

  return (
    <Modal title={t('gate.title')} onClose={onClose} width={380}>
      <div className="flex flex-col gap-4">
        <p className="text-sm text-muted leading-relaxed">{t('gate.text')}</p>
        <label className="flex flex-col gap-1.5 text-sm font-semibold text-muted">
          {t('gate.age')}
          <input
            type="number"
            min={1}
            max={120}
            value={age}
            onChange={(event) => {
              setAge(event.target.value);
              setError(false);
            }}
            className="h-10 px-3 rounded-lg bg-background border border-border text-foreground font-mono
                       focus:outline-2 focus:outline-primary/60"
          />
        </label>
        {error && <div className="text-sm font-semibold text-red-600">{t('gate.error')}</div>}
        <button
          type="button"
          onClick={confirm}
          className="h-10 rounded-lg bg-primary text-white text-sm font-bold hover:brightness-110 transition"
        >
          {t('gate.confirm')}
        </button>
      </div>
    </Modal>
  );
}
