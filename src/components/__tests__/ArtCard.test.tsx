import { screen } from '@testing-library/react';
import { describe, expect, it } from 'vitest';

import type { ArtDto } from '@/api/contracts';
import { ArtCard } from '@/components/ArtCard';
import { renderWithProviders } from '@/test/utils';

const art: ArtDto = {
  id: 7,
  title: 'Cat',
  content: '/\\_/\\\n( o.o )',
  author: null,
  copies: 0,
  sourceCopies: 1200,
  favorite: false,
  origin: 'seed',
  nsfw: false,
  createdAt: null,
  addedAt: 1,
  categories: [],
};

describe('ArtCard', () => {
  /**
   * Regression: the card used to be a <button> containing the copy <button>.
   * Nested interactive content is invalid HTML; browsers hoist the inner
   * button out, which broke focus order and the copy hit target.
   */
  it('never nests a button inside another button', () => {
    const { container } = renderWithProviders(<ArtCard art={art} />);
    expect(container.querySelectorAll('button button')).toHaveLength(0);
    // open, favourite, copy
    expect(container.querySelectorAll('button')).toHaveLength(3);
  });

  it('labels the open action with the art title and formats the counter', () => {
    renderWithProviders(<ArtCard art={art} />);
    expect(screen.getByRole('button', { name: 'Open Cat' })).toBeInTheDocument();
    expect(screen.getByText('1.2k')).toBeInTheDocument();
  });

  it('shows the title as text, not only in the aria label', () => {
    renderWithProviders(<ArtCard art={art} />);
    expect(screen.getByText('Cat')).toBeInTheDocument();
  });

  it('exposes the favourite mark as a pressed state', () => {
    renderWithProviders(<ArtCard art={{ ...art, favorite: true }} />);
    expect(screen.getByRole('button', { name: 'Remove from favourites' })).toHaveAttribute(
      'aria-pressed',
      'true',
    );
  });
});
