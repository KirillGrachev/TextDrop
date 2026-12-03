import { beforeEach, describe, expect, it } from 'vitest';

import type { SearchParamsDto } from '@/api/contracts';
import {
  demoInvoke,
  resetDemoCatalog,
  slugify,
  textKey,
  trimArtContent,
} from '@/api/demo/demoBackend';
import type {
  ArtDto,
  CategoryDto,
  ImportSummaryDto,
  SearchPageDto,
  SeedStatusDto,
} from '@/api/contracts';

const search = (params: SearchParamsDto) => demoInvoke<SearchPageDto>('search_arts', { params });

beforeEach(() => resetDemoCatalog());

describe('demo catalog parity with the Rust storage layer', () => {
  it('hides NSFW work unless explicitly included', () => {
    expect(search({}).items.every((art) => !art.nsfw)).toBe(true);
    expect(search({ includeNsfw: true }).total).toBe(8);
    expect(search({}).total).toBe(7);
  });

  it('orders by copies then recency, and by recency for "new"', () => {
    expect(search({}).items[0].title).toBe('Cat');
    expect(search({ sort: 'new' }).items[0].title).toBe('Heart');
  });

  it('filters by category and by a case-insensitive substring of title or body', () => {
    expect(search({ categoryId: 3 }).items.map((art) => art.title)).toEqual(['Table flip']);
    expect(search({ query: 'GOOD GAME' }).total).toBe(1);
    expect(search({ query: 'o.o' }).total).toBe(1);
    expect(search({ query: '   ' }).total).toBe(7);
  });

  it('folds Unicode case and yo exactly like the Rust key', () => {
    expect(textKey('Кот')).toBe('кот');
    expect(textKey('ЁЖИК')).toBe('ежик');
    expect(textKey('KOREA')).toBe('korea');
  });

  it('finds a work by a case-folded substring of the author', () => {
    const seeded = search({}).items;
    const withAuthor = seeded.find((art) => art.author);
    expect(withAuthor).toBeDefined();
    const author = withAuthor!.author!;
    expect(search({ query: author.toUpperCase() }).total).toBeGreaterThan(0);
    expect(search({ author: author.toUpperCase() }).items.map((art) => art.author)).toContain(
      author,
    );
    expect(search({ author: 'nobody-here' }).total).toBe(0);
  });

  it('orders by the folded title for "title"', () => {
    const titles = search({ sort: 'title', includeNsfw: true }).items.map((art) =>
      art.title.toLowerCase(),
    );
    expect(titles).toEqual([...titles].sort());
  });

  it('narrows the page by origin and by the favourite mark', () => {
    expect(search({ origin: 'local' }).total).toBe(0);
    expect(search({ origin: 'seed' }).total).toBe(7);
    expect(search({ favorite: true }).total).toBe(0);

    const id = demoInvoke<number>('add_art', {
      input: { title: 'Mine', content: '^_^', categoryIds: [], nsfw: false },
    });
    const mine = demoInvoke<ArtDto>('get_art', { id });
    expect(mine.origin).toBe('local');
    expect(mine.sourceCopies).toBe(0);
    expect(search({ origin: 'local' }).items.map((art) => art.title)).toEqual(['Mine']);
  });

  it('keeps the published counter apart from the local one', () => {
    const first = search({}).items[0];
    expect(first.copies).toBe(0);
    expect(first.sourceCopies).toBeGreaterThan(0);
    demoInvoke('report_copy', { id: first.id });
    const after = demoInvoke<ArtDto>('get_art', { id: first.id });
    expect(after.copies).toBe(1);
    expect(after.sourceCopies).toBe(first.sourceCopies);
  });

  it('edits and deletes the user work, and refuses seeded work', () => {
    const id = demoInvoke<number>('add_art', {
      input: { title: 'Mine', content: '^_^', categoryIds: [], nsfw: false },
    });
    demoInvoke('update_art', {
      id,
      input: { title: 'Renamed', content: 'o_O', categoryIds: [1], nsfw: true },
    });
    const edited = demoInvoke<ArtDto>('get_art', { id });
    expect(edited.title).toBe('Renamed');
    expect(edited.nsfw).toBe(true);
    expect(edited.categories.map((category) => category.id)).toEqual([1]);

    const seeded = search({}).items.find((art) => art.origin === 'seed')!;
    expect(() =>
      demoInvoke('update_art', {
        id: seeded.id,
        input: { title: 'x', content: 'y', categoryIds: [], nsfw: false },
      }),
    ).toThrow(/cannot be edited/);
    expect(() => demoInvoke('delete_art', { id: seeded.id })).toThrow(/cannot be deleted/);

    demoInvoke('delete_art', { id });
    expect(() => demoInvoke('get_art', { id })).toThrow(/not found/);
  });

  it('marks favourites and finds a duplicate paste', () => {
    const first = search({}).items[0];
    demoInvoke('set_favorite', { id: first.id, favorite: true });
    expect(search({ favorite: true }).items.map((art) => art.id)).toEqual([first.id]);
    expect(demoInvoke<number | null>('find_duplicate', { content: first.content })).toBe(first.id);
    expect(demoInvoke<number | null>('find_duplicate', { content: 'nothing like it' })).toBeNull();
  });

  it('exports and re-imports the collection without duplicating it', () => {
    const count = demoInvoke<number>('export_catalog', { path: 'demo.json' });
    expect(count).toBe(8);
    const summary = demoInvoke<ImportSummaryDto>('import_catalog', { path: 'demo.json' });
    expect(summary.artsAdded).toBe(0);
    expect(summary.artsUpdated).toBe(8);
    expect(search({ includeNsfw: true }).total).toBe(8);
  });

  it('paginates without overlap and clamps the limit', () => {
    const first = search({ sort: 'new', limit: 3, offset: 0 });
    const second = search({ sort: 'new', limit: 3, offset: 3 });
    const ids = [...first.items, ...second.items].map((art) => art.id);
    expect(new Set(ids).size).toBe(6);
    expect(first.total).toBe(7);
    expect(search({ limit: 0 }).items.length).toBe(1);
    expect(search({ limit: 10_000 }).items.length).toBe(7);
    expect(search({ offset: -5 }).items.length).toBe(7);
  });

  it('ranks similar work by the number of shared categories', () => {
    const similar = demoInvoke<ArtDto[]>('list_similar', { id: 1, limit: 4 });
    expect(similar.length).toBeGreaterThan(0);
    expect(similar.every((art) => art.id !== 1)).toBe(true);
    // Art 4 shares both Cartoon and Korea with art 1.
    expect(similar[0].id).toBe(4);
  });

  it('reports a missing art as NOT_FOUND', () => {
    expect(() => demoInvoke('get_art', { id: 999 })).toThrowError(
      expect.objectContaining({ code: 'NOT_FOUND' }),
    );
    expect(() => demoInvoke('report_copy', { id: 999 })).toThrowError(
      expect.objectContaining({ code: 'NOT_FOUND' }),
    );
  });

  it('increments the copy counter', () => {
    const before = demoInvoke<ArtDto>('get_art', { id: 1 }).copies;
    demoInvoke('report_copy', { id: 1 });
    expect(demoInvoke<ArtDto>('get_art', { id: 1 }).copies).toBe(before + 1);
  });

  it('deduplicates categories by slug and rejects unusable names', () => {
    const created = demoInvoke<CategoryDto>('create_category', { title: 'My cats' });
    const again = demoInvoke<CategoryDto>('create_category', { title: 'my-cats!' });
    expect(again.id).toBe(created.id);
    expect(created.kind).toBe('custom');
    for (const title of ['   ', '!!!', 'x'.repeat(41)]) {
      expect(() => demoInvoke('create_category', { title })).toThrowError(
        expect.objectContaining({ code: 'VALIDATION' }),
      );
    }
  });

  it('validates and stores a user art', () => {
    const id = demoInvoke<number>('add_art', {
      input: { title: ' Mine ', content: '\n  (^_^)  \n\n', categoryIds: [1, 1], nsfw: false },
    });
    const stored = demoInvoke<ArtDto>('get_art', { id });
    expect(stored.title).toBe('Mine');
    expect(stored.content).toBe('  (^_^)');
    expect(stored.categories).toHaveLength(1);
    expect(stored.copies).toBe(0);
  });

  it('rejects empty, overlong and unknown-category input', () => {
    const base = { title: 'ok', content: '(^_^)', categoryIds: [], nsfw: false };
    for (const input of [
      { ...base, title: '  ' },
      { ...base, content: ' \n ' },
      { ...base, title: 'x'.repeat(121) },
      { ...base, content: 'x'.repeat(20_001) },
      { ...base, categoryIds: [999] },
    ]) {
      expect(() => demoInvoke('add_art', { input })).toThrowError(
        expect.objectContaining({ code: 'VALIDATION' }),
      );
    }
  });

  it('reports a seeded status and never claims to be running', () => {
    const status = demoInvoke<SeedStatusDto>('seed_status');
    expect(status.state).toBe('done');
    expect(status.seeded).toBe(8);
    expect(typeof status.seededAt).toBe('number');
    expect(status).not.toHaveProperty('lastError');
  });

  it('refuses commands it does not implement', () => {
    expect(() => demoInvoke('show_main_window')).toThrowError(
      expect.objectContaining({ code: 'NOT_RUNNING_IN_DESKTOP' }),
    );
  });
});

describe('slugify', () => {
  it('mirrors the Rust implementation', () => {
    expect(slugify('Trash Talk')).toBe('trash-talk');
    expect(slugify('  20RR   Delivery! ')).toBe('20rr-delivery');
    expect(slugify('한국')).toBe('한국');
    expect(slugify('!!!')).toBe('');
  });
});

describe('trimArtContent', () => {
  it('trims line tails and empty edges but keeps inner breaks', () => {
    expect(trimArtContent('\r\n  a  \r\n b \r\n\r\n')).toBe('  a\n b');
    expect(trimArtContent('   \n  ')).toBe('');
    expect(trimArtContent('a\n\nb')).toBe('a\n\nb');
  });
});
