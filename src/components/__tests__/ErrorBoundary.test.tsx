import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { ErrorBoundary } from '@/components/ErrorBoundary';

/** Models a transient render failure: it throws until the cause is cleared. */
let failing = true;

function Boom() {
  if (failing) {
    throw new Error('screen exploded');
  }
  return <div>healthy screen</div>;
}

function Harness() {
  return (
    <ErrorBoundary title="Broken screen" message="Try again" retryLabel="Retry">
      <Boom />
    </ErrorBoundary>
  );
}

beforeEach(() => {
  failing = true;
});

describe('ErrorBoundary', () => {
  it('renders children while nothing throws', () => {
    render(
      <ErrorBoundary title="t" message="m" retryLabel="r">
        <div>fine</div>
      </ErrorBoundary>,
    );
    expect(screen.getByText('fine')).toBeInTheDocument();
  });

  it('shows an alert with the error message instead of a blank window', () => {
    const spy = vi.spyOn(console, 'error').mockImplementation(() => {});
    render(<Harness />);
    expect(screen.getByRole('alert')).toBeInTheDocument();
    expect(screen.getByText('Broken screen')).toBeInTheDocument();
    expect(screen.getByText('screen exploded')).toBeInTheDocument();
    spy.mockRestore();
  });

  it('recovers when the retry button is pressed', async () => {
    const spy = vi.spyOn(console, 'error').mockImplementation(() => {});
    render(<Harness />);
    failing = false;
    await userEvent.click(screen.getByRole('button', { name: 'Retry' }));
    expect(screen.queryByRole('alert')).not.toBeInTheDocument();
    expect(screen.getByText('healthy screen')).toBeInTheDocument();
    spy.mockRestore();
  });
});
