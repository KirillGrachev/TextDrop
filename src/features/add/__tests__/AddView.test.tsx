import { screen, waitFor } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, describe, expect, it } from 'vitest';

import { addArt, getArt } from '@/api/arts';
import { resetDemoCatalog } from '@/api/demo/demoBackend';
import { DEMO_ARTS } from '@/api/demo/fixtures';
import { AddView } from '@/features/add/AddView';
import { renderWithProviders } from '@/test/utils';

const DRAFT_KEY = 'textdrop-add-draft';

describe('AddView', () => {
  beforeEach(() => {
    resetDemoCatalog();
    window.localStorage.clear();
  });

  it('counts the title and the text against the storage limits', async () => {
    renderWithProviders(<AddView />, { route: '/add' });
    expect(screen.getByTestId('add-title-count')).toHaveTextContent('0/120');
    await userEvent.type(screen.getByLabelText('Title'), 'Cat');
    expect(screen.getByTestId('add-title-count')).toHaveTextContent('3/120');
    await userEvent.type(screen.getByPlaceholderText('Paste your art here...'), 'o.o');
    expect(screen.getByTestId('add-content-count')).toHaveTextContent('3/20000 characters');
  });

  it('refuses a title over the limit instead of sending a doomed write', async () => {
    renderWithProviders(<AddView />, { route: '/add' });
    await userEvent.type(screen.getByPlaceholderText('Paste your art here...'), 'o.o');
    await userEvent.type(screen.getByLabelText('Title'), 'x'.repeat(121));
    expect(screen.getByLabelText('Title')).toHaveAttribute('aria-invalid', 'true');
    expect(screen.getByRole('button', { name: 'Add to collection' })).toBeDisabled();
  });

  it('warns when the chat payload is long enough for the game to cut it', async () => {
    renderWithProviders(<AddView />, { route: '/add' });
    expect(screen.queryByTestId('add-chat-warning')).not.toBeInTheDocument();
    await userEvent.type(
      screen.getByPlaceholderText('Paste your art here...'),
      `${'a'.repeat(300)}\n${'b'.repeat(300)}`,
    );
    await waitFor(() => expect(screen.getByTestId('add-chat-warning')).toBeInTheDocument());
    expect(screen.getByTestId('add-chat-warning')).toHaveTextContent('601 characters');
  });

  it('points at an existing work with the same text', async () => {
    renderWithProviders(<AddView />, { route: '/add' });
    await userEvent.type(
      screen.getByPlaceholderText('Paste your art here...'),
      DEMO_ARTS[0].content,
    );
    await waitFor(() => expect(screen.getByTestId('add-duplicate')).toBeInTheDocument(), {
      timeout: 2000,
    });
    await userEvent.click(screen.getByRole('button', { name: 'Open it' }));
    await waitFor(() => expect(screen.getByTestId('location-probe')).toHaveTextContent('/art/1'));
  });

  it('restores a draft and lets the user throw it away', async () => {
    window.localStorage.setItem(DRAFT_KEY, JSON.stringify({ title: 'Draft', content: 'o.o' }));
    renderWithProviders(<AddView />, { route: '/add' });
    await waitFor(() => expect(screen.getByLabelText('Title')).toHaveValue('Draft'));
    await userEvent.click(screen.getByRole('button', { name: 'Clear draft' }));
    expect(screen.getByLabelText('Title')).toHaveValue('');
    expect(window.localStorage.getItem(DRAFT_KEY)).toBeNull();
  });

  it('saves a new work and opens its card', async () => {
    renderWithProviders(<AddView />, { route: '/add' });
    await userEvent.type(screen.getByLabelText('Title'), 'Owl');
    await userEvent.type(screen.getByPlaceholderText('Paste your art here...'), '{{o,o}}');
    await userEvent.click(screen.getByRole('button', { name: 'Add to collection' }));
    await waitFor(() => expect(screen.getByTestId('location-probe')).toHaveTextContent('/art/9'));
    expect((await getArt(9)).title).toBe('Owl');
    expect(window.localStorage.getItem(DRAFT_KEY)).toBeNull();
  });

  it('loads an existing work in edit mode and saves the change', async () => {
    const id = await addArt({ title: 'Owl', content: '{{o,o}}', categoryIds: [1], nsfw: false });
    renderWithProviders(<AddView />, { route: `/add?edit=${id}` });
    await waitFor(() => expect(screen.getByLabelText('Title')).toHaveValue('Owl'));
    expect(screen.getByRole('heading', { name: 'Edit art' })).toBeInTheDocument();
    expect(screen.getByRole('button', { name: 'Cartoon' })).toBeInTheDocument();

    const title = screen.getByLabelText('Title');
    await userEvent.clear(title);
    await userEvent.type(title, 'Owl II');
    await userEvent.click(screen.getByRole('button', { name: 'Save changes' }));
    await waitFor(() =>
      expect(screen.getByTestId('location-probe')).toHaveTextContent(`/art/${id}`),
    );
    const saved = await getArt(id);
    expect(saved.title).toBe('Owl II');
    expect(saved.categories.map((category) => category.id)).toEqual([1]);
  });

  it('does not treat the edited work as its own duplicate', async () => {
    const id = await addArt({ title: 'Owl', content: '{{o,o}}', categoryIds: [], nsfw: false });
    renderWithProviders(<AddView />, { route: `/add?edit=${id}` });
    await waitFor(() => expect(screen.getByLabelText('Title')).toHaveValue('Owl'));
    await new Promise((resolve) => setTimeout(resolve, 500));
    expect(screen.queryByTestId('add-duplicate')).not.toBeInTheDocument();
  });
});
