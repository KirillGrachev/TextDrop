import { useQuery } from '@tanstack/react-query';
import { Settings } from 'lucide-react';
import { useTranslation } from 'react-i18next';
import { useNavigate } from 'react-router-dom';

import { appVersion } from '@/api/system';
import { Modal } from '@/components/ui/Modal';

/**
 * About: what the application is, which build is running and the licence.
 *
 * Preferences and the catalog refresh used to be duplicated here and on the
 * Settings screen; they live in Settings only, and this dialog links to it.
 */
export function AboutModal({ onClose }: { onClose: () => void }) {
  const { t } = useTranslation();
  const navigate = useNavigate();

  // The demo backend answers app_version too, so the screen is not blank in a
  // browser; the suffix makes it obvious which build is running.
  const { data: version } = useQuery({
    queryKey: ['system', 'version'],
    queryFn: appVersion,
  });

  return (
    <Modal title={t('about.title')} onClose={onClose}>
      <div className="flex flex-col gap-4">
        <div className="flex items-center gap-3">
          <span className="grid place-items-center w-10 h-10 rounded-xl bg-primary text-white">
            <pre className="art-pre text-[7px] leading-[1.1]" aria-hidden>
              {'/\\_/\\\n(o.o)\n> ^ <'}
            </pre>
          </span>
          <div>
            <div className="font-extrabold text-foreground">TextDrop</div>
            <div className="text-sm text-muted">
              {t('about.version')}: <span className="font-mono">{version ?? '…'}</span>
            </div>
          </div>
        </div>

        <p className="text-sm text-muted leading-relaxed">{t('about.description')}</p>

        <div className="text-xs text-muted/80">{t('about.license')} · © Kirill Grachev, 2026</div>

        <button
          type="button"
          onClick={() => {
            onClose();
            navigate('/settings');
          }}
          className="h-10 px-4 inline-flex items-center gap-2 rounded-lg bg-background border border-border
                     text-sm font-semibold text-foreground hover:border-primary/40 transition w-fit"
        >
          <Settings size={15} />
          {t('about.openSettings')}
        </button>
      </div>
    </Modal>
  );
}
