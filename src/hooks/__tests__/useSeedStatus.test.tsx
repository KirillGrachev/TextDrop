import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { renderHook } from '@testing-library/react';
import type { ReactNode } from 'react';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

const unlisten = vi.fn();
let resolveListen: ((fn: () => void) => void) | null = null;

vi.mock('@/api/seed', () => ({
  seedStatus: vi.fn(async () => ({ state: 'done', total: 8, seeded: 8 })),
  onSeedEvent: vi.fn(
    () =>
      new Promise<() => void>((resolve) => {
        resolveListen = resolve;
      }),
  ),
}));

import { useSeedEvents } from '@/hooks/useSeedStatus';

function wrapper({ children }: { children: ReactNode }) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return <QueryClientProvider client={client}>{children}</QueryClientProvider>;
}

beforeEach(() => {
  unlisten.mockClear();
  resolveListen = null;
});

afterEach(() => vi.clearAllMocks());

describe('useSeedEvents', () => {
  /**
   * Regression: `listen` resolves asynchronously. Unmounting before it settled
   * used to leave the channel listener attached for the lifetime of the window,
   * and StrictMode's double mount doubled it.
   */
  it('unsubscribes when the component unmounts before listen resolves', async () => {
    const { unmount } = renderHook(() => useSeedEvents(), { wrapper });
    expect(resolveListen).not.toBeNull();
    unmount();
    resolveListen?.(unlisten);
    await Promise.resolve();
    expect(unlisten).toHaveBeenCalledTimes(1);
  });

  it('unsubscribes on a normal unmount after listen resolved', async () => {
    const { unmount } = renderHook(() => useSeedEvents(), { wrapper });
    resolveListen?.(unlisten);
    await Promise.resolve();
    expect(unlisten).not.toHaveBeenCalled();
    unmount();
    expect(unlisten).toHaveBeenCalledTimes(1);
  });
});
