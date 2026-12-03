/**
 * Browser demo fixtures.
 *
 * The demo backend exists so `npm run dev` is useful without Tauri, Rust or a
 * network seed, and so Playwright can drive the real screens. The data is
 * invented for this repository: no upstream content is redistributed here.
 */
import type { ArtDto, CategoryDto } from '@/api/contracts';

/** Categories the demo catalog starts with. */
export const DEMO_CATEGORIES: CategoryDto[] = [
  { id: 1, slug: 'cartoon', title: 'Cartoon', kind: 'type', sort: 0 },
  { id: 2, slug: 'text', title: 'Text', kind: 'type', sort: 0 },
  { id: 3, slug: 'trash-talk', title: 'Trash Talk', kind: 'type', sort: 0 },
  { id: 4, slug: 'nsfw', title: 'NSFW', kind: 'type', sort: 0 },
  { id: 5, slug: 'korea', title: 'Korea', kind: 'region', sort: 0 },
  { id: 6, slug: 'brazil', title: 'Brazil', kind: 'region', sort: 0 },
];

const CATEGORY_BY_ID = new Map(DEMO_CATEGORIES.map((category) => [category.id, category]));

function categories(...ids: number[]): CategoryDto[] {
  return ids.map((id) => {
    const category = CATEGORY_BY_ID.get(id);
    if (!category) {
      throw new Error(`demo fixture references unknown category ${id}`);
    }
    return category;
  });
}

/** Works the demo catalog starts with, newest last. */
export const DEMO_ARTS: ArtDto[] = [
  {
    id: 1,
    title: 'Cat',
    content: ' /\\_/\\\n( o.o )\n > ^ <',
    author: 'demo',
    copies: 0,
    sourceCopies: 1840,
    favorite: false,
    origin: 'seed',
    nsfw: false,
    createdAt: 1_762_000_000,
    addedAt: 1_762_000_000,
    categories: categories(1, 5),
  },
  {
    id: 2,
    title: 'Blocks',
    content: '█▓▒░\n▒█▀█▒\n░▒▓█',
    author: null,
    copies: 0,
    sourceCopies: 920,
    favorite: false,
    origin: 'seed',
    nsfw: false,
    createdAt: 1_762_000_100,
    addedAt: 1_762_000_100,
    categories: categories(1, 6),
  },
  {
    id: 3,
    title: 'Good game',
    content: 'Good game everyone!',
    author: 'demo',
    copies: 0,
    sourceCopies: 640,
    favorite: false,
    origin: 'seed',
    nsfw: false,
    createdAt: 1_762_000_200,
    addedAt: 1_762_000_200,
    categories: categories(2),
  },
  {
    id: 4,
    title: 'Shrug',
    content: '¯\\_(ツ)_/¯',
    author: null,
    copies: 0,
    sourceCopies: 410,
    favorite: false,
    origin: 'seed',
    nsfw: false,
    createdAt: 1_762_000_300,
    addedAt: 1_762_000_300,
    categories: categories(1, 5),
  },
  {
    id: 5,
    title: 'Table flip',
    content: '(╯°□°）╯︵ ┻━┻',
    author: 'demo',
    copies: 0,
    sourceCopies: 300,
    favorite: false,
    origin: 'seed',
    nsfw: false,
    createdAt: 1_762_000_400,
    addedAt: 1_762_000_400,
    categories: categories(3),
  },
  {
    id: 6,
    title: 'Sparkle',
    content: '✦ ✧ ✦\n ✧ ✦ ✧',
    author: null,
    copies: 0,
    sourceCopies: 120,
    favorite: false,
    origin: 'seed',
    nsfw: false,
    createdAt: 1_762_000_500,
    addedAt: 1_762_000_500,
    categories: categories(1),
  },
  {
    id: 7,
    title: 'Adults only sample',
    content: '▒▒▒▒\n▒  ▒\n▒▒▒▒',
    author: null,
    copies: 0,
    sourceCopies: 90,
    favorite: false,
    origin: 'seed',
    nsfw: true,
    createdAt: 1_762_000_600,
    addedAt: 1_762_000_600,
    categories: categories(4),
  },
  {
    id: 8,
    title: 'Heart',
    content: ' ♥ ♥\n♥   ♥\n ♥ ♥\n  ♥',
    author: 'demo',
    copies: 0,
    sourceCopies: 45,
    favorite: false,
    origin: 'seed',
    nsfw: false,
    createdAt: 1_762_000_700,
    addedAt: 1_762_000_700,
    categories: categories(1, 6),
  },
];
