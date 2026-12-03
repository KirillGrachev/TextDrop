import { useState } from 'react';
import { useTranslation } from 'react-i18next';

import { Modal } from '@/components/ui/Modal';
import { useAppStore } from '@/store/useAppStore';

interface NsfwGateModalProps {
  onClose: () => void;
  /** Called once the age is accepted, so the caller can reveal the section. */
  onUnlocked: () => void;
}

/**
 * Age gate for the 18+ section: the NSFW toggle opens this dialog, and the
 * confirmation is held for the session. A rejected value keeps the dialog open.
 */
export function NsfwGateModal({ onClose, onUnlocked }: NsfwGateModalProps) {
  const { t } = useTranslation();
  const unlockNsfw = useAppStore((state) => state.unlockNsfw);
  const [age, setAge] = useState('');
  const [error, setError] = useState(false);

  function confirm() {
    // Number(), not parseInt(): "18abc" must not pass as 18.
    const parsed = age.trim() === '' ? Number.NaN : Number(age);
    if (!unlockNsfw(parsed)) {
      setError(true);
      return;
    }
    // Confirming the age is the user's answer to the toggle: without this the
    // dialog closed and the switch stayed off, so 18+ content only appeared
    // after a second click.
    onUnlocked();
    onClose();
  }

  return (
    <Modal title={t('gate.title')} onClose={onClose} width={380}>
      <form
        className="flex flex-col gap-4"
        onSubmit={(event) => {
          event.preventDefault();
          confirm();
        }}
      >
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
            aria-invalid={error}
            className="h-10 px-3 rounded-lg bg-background border border-border text-foreground font-mono
                       focus:outline-2 focus:outline-primary/60"
          />
        </label>
        {error && (
          <div role="alert" className="text-sm font-semibold text-red-600">
            {t('gate.error')}
          </div>
        )}
        <button
          type="submit"
          className="h-10 rounded-lg bg-primary text-white text-sm font-bold hover:brightness-110 transition"
        >
          {t('gate.confirm')}
        </button>
      </form>
    </Modal>
  );
}
