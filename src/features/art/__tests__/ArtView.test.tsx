import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { addArt, getArt } from '@/api/arts';
import { resetDemoCatalog } from '@/api/demo/demoBackend';
import { ArtView } from '@/features/art/ArtView';
import { renderWithProviders } from '@/test/utils';

/**
 * The card is rendered under a route so `useParams` sees the id; the probe
 * records where a navigation went.
 */
function renderArt(id: number | string) {
  return renderWithProviders(<ArtView />, { route: `/art/${id}`, path: '/art/:id' });
}

describe('ArtView', () => {
  beforeEach(() => {
    resetDemoCatalog();
  });

  it('shows the text as selectable content with a text alternative', async () => {
    renderArt(1);
    const text = await screen.findByTestId('art-text');
    expect(text).toHaveAccessibleName('Text art, 3 lines');
    expect(text.className).toContain('select-text');
    expect(screen.getByText('The text can be selected and copied manually.')).toBeInTheDocument();
  });

  it('marks a favourite and keeps the state after a refetch', async () => {
    renderArt(1);
    const favourite = await screen.findByTestId('art-favorite');
    expect(favourite).toHaveAttribute('aria-pressed', 'false');
    await userEvent.click(favourite);
    await waitFor(() => expect(favourite).toHaveAttribute('aria-pressed', 'true'));
    expect((await getArt(1)).favorite).toBe(true);
  });

  it('does not offer edit or delete for a work from the source', async () => {
    renderArt(1);
    await screen.findByTestId('art-text');
    expect(screen.queryByRole('button', { name: 'Edit' })).not.toBeInTheDocument();
    expect(screen.queryByRole('button', { name: 'Delete' })).not.toBeInTheDocument();
  });

  it('offers edit and delete for a work of the user', async () => {
    const id = await addArt({ title: 'Mine', content: 'o.o', categoryIds: [], nsfw: false });
    renderArt(id);
    expect(await screen.findByRole('button', { name: 'Edit' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Delete' })).toBeInTheDocument();
  });

  it('opens the editor for the current work', async () => {
    const id = await addArt({ title: 'Mine', content: 'o.o', categoryIds: [], nsfw: false });
    renderArt(id);
    await userEvent.click(await screen.findByRole('button', { name: 'Edit' }));
    await waitFor(() =>
      expect(screen.getByTestId('location-probe')).toHaveTextContent(`/add?edit=${id}`),
    );
  });

  it('keeps the work when the delete confirmation is dismissed', async () => {
    const id = await addArt({ title: 'Mine', content: 'o.o', categoryIds: [], nsfw: false });
    const confirm = vi.spyOn(window, 'confirm').mockReturnValue(false);
    renderArt(id);
    await userEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    expect(confirm).toHaveBeenCalledOnce();
    expect((await getArt(id)).title).toBe('Mine');
    confirm.mockRestore();
  });

  it('deletes the work and returns to the catalog when confirmed', async () => {
    const id = await addArt({ title: 'Mine', content: 'o.o', categoryIds: [], nsfw: false });
    const confirm = vi.spyOn(window, 'confirm').mockReturnValue(true);
    renderArt(id);
    await userEvent.click(await screen.findByRole('button', { name: 'Delete' }));
    await waitFor(() => expect(screen.getByTestId('location-probe')).toHaveTextContent('/catalog'));
    await expect(getArt(id)).rejects.toThrow();
    confirm.mockRestore();
  });

  it('reports a malformed id without asking the backend', async () => {
    renderArt('abc');
    expect(await screen.findByRole('heading', { name: 'Art not found' })).toBeInTheDocument();
  });
});
