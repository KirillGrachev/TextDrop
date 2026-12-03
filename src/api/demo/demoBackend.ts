/**
 * In-memory backend for the browser demo mode.
 *
 * It implements the same command names and the same filtering, ordering and
 * pagination semantics as `textdrop-catalog`, so screens behave identically
 * outside Tauri. It is the only place outside `backend.ts` that knows the
 * command names, and it never reaches the network or the filesystem.
 *
 * The only deliberate difference from the Rust side is where state lives:
 * module memory reset on reload, not SQLite. Matching, ordering, filters and
 * validation are kept in step with `textdrop-catalog` and pinned by the shared
 * cases in `src/api/demo/__tests__`.
 */
import type {
  AddArtInput,
  ArtDto,
  CatalogExport,
  CategoryDto,
  ImportSummaryDto,
  SearchPageDto,
  SearchParamsDto,
  SeedStatusDto,
  SeedSummaryDto,
  UpdateArtInput,
} from '@/api/contracts';
import { ApiError } from '@/api/errors';
import { DEMO_ARTS, DEMO_CATEGORIES } from '@/api/demo/fixtures';

const DEFAULT_LIMIT = 48;
const MAX_LIMIT = 200;
const MAX_SIMILAR = 24;
const MAX_TITLE_CHARS = 120;
const MAX_CONTENT_CHARS = 20_000;
const MAX_CATEGORY_TITLE_CHARS = 40;

interface DemoState {
  categories: CategoryDto[];
  arts: ArtDto[];
  nextArtId: number;
  nextCategoryId: number;
}

function initialState(): DemoState {
  return {
    categories: DEMO_CATEGORIES.map((category) => ({ ...category })),
    arts: DEMO_ARTS.map((art) => ({ ...art, categories: [...art.categories] })),
    nextArtId: Math.max(...DEMO_ARTS.map((art) => art.id)) + 1,
    nextCategoryId: Math.max(...DEMO_CATEGORIES.map((category) => category.id)) + 1,
  };
}

let state = initialState();

/** Restore the fixtures. Used by tests and by the demo "reset" affordance. */
export function resetDemoCatalog(): void {
  state = initialState();
}

/**
 * Mirrors `db::model::text_key`: Unicode lower case with `ё` folded to `е`.
 * SQLite cannot do this itself, so the Rust side stores folded keys and folds
 * the query the same way.
 */
export function textKey(raw: string): string {
  return raw.toLowerCase().replace(/ё/g, 'е');
}

/** Mirrors `db::write::slugify`. */
export function slugify(title: string): string {
  let slug = '';
  let pendingDash = false;
  for (const ch of title.toLowerCase()) {
    if (/[\p{L}\p{N}]/u.test(ch)) {
      if (pendingDash && slug.length > 0) {
        slug += '-';
      }
      pendingDash = false;
      slug += ch;
    } else if (slug.length > 0) {
      pendingDash = true;
    }
  }
  return slug;
}

/** Mirrors `db::write::trim_art_content`. */
export function trimArtContent(raw: string): string {
  const lines = raw
    .replace(/\r/g, '')
    .split('\n')
    .map((line) => line.trimEnd());
  let first = 0;
  let last = lines.length - 1;
  while (first <= last && lines[first].trim() === '') first += 1;
  while (last >= first && lines[last].trim() === '') last -= 1;
  return first > last ? '' : lines.slice(first, last + 1).join('\n');
}

function categoriesOf(artId: number): CategoryDto[] {
  const art = state.arts.find((item) => item.id === artId);
  return art ? [...art.categories] : [];
}

function search(params: SearchParamsDto): SearchPageDto {
  const query = textKey((params.query ?? '').trim());
  const author = textKey((params.author ?? '').trim());
  const includeNsfw = params.includeNsfw === true;
  const matched = state.arts.filter((art) => {
    if (!includeNsfw && art.nsfw) return false;
    if (params.categoryId != null && !art.categories.some((c) => c.id === params.categoryId)) {
      return false;
    }
    if (params.origin != null && art.origin !== params.origin) return false;
    if (params.favorite === true && !art.favorite) return false;
    if (author && !textKey(art.author ?? '').includes(author)) return false;
    if (query) {
      const haystack = textKey(`${art.title}\n${art.author ?? ''}\n${art.content}`);
      if (!haystack.includes(query)) return false;
    }
    return true;
  });

  const sort = params.sort ?? 'popular';
  matched.sort((a, b) => {
    if (sort === 'new') {
      return b.addedAt - a.addedAt || b.id - a.id;
    }
    if (sort === 'title') {
      const left = textKey(a.title);
      const right = textKey(b.title);
      return left < right ? -1 : left > right ? 1 : a.id - b.id;
    }
    const popularity = (art: ArtDto) => art.copies + art.sourceCopies;
    return popularity(b) - popularity(a) || b.addedAt - a.addedAt || b.id - a.id;
  });

  const limit = Math.min(Math.max(params.limit ?? DEFAULT_LIMIT, 1), MAX_LIMIT);
  const offset = Math.max(params.offset ?? 0, 0);
  return {
    items: matched.slice(offset, offset + limit).map((art) => ({ ...art })),
    total: matched.length,
  };
}

function similar(id: number, limit: number): ArtDto[] {
  const target = state.arts.find((art) => art.id === id);
  if (!target) return [];
  const targetIds = new Set(target.categories.map((category) => category.id));
  const capped = Math.min(Math.max(limit, 1), MAX_SIMILAR);
  return state.arts
    .filter((art) => art.id !== id)
    .map((art) => ({
      art,
      overlap: art.categories.filter((category) => targetIds.has(category.id)).length,
    }))
    .filter((entry) => entry.overlap > 0)
    .sort(
      (a, b) =>
        b.overlap - a.overlap ||
        b.art.copies + b.art.sourceCopies - (a.art.copies + a.art.sourceCopies) ||
        b.art.id - a.art.id,
    )
    .slice(0, capped)
    .map((entry) => ({ ...entry.art }));
}

function createCategory(title: string): CategoryDto {
  const trimmed = title.trim();
  if (!trimmed) {
    throw new ApiError({ code: 'VALIDATION', message: 'category name is empty' });
  }
  if ([...trimmed].length > MAX_CATEGORY_TITLE_CHARS) {
    throw new ApiError({
      code: 'VALIDATION',
      message: `category name is longer than ${MAX_CATEGORY_TITLE_CHARS} characters`,
    });
  }
  const slug = slugify(trimmed);
  if (!slug) {
    throw new ApiError({
      code: 'VALIDATION',
      message: 'category name contains no letters or digits',
    });
  }
  const existing = state.categories.find((category) => category.slug === slug);
  if (existing) return { ...existing };
  const created: CategoryDto = {
    id: state.nextCategoryId++,
    slug,
    title: trimmed,
    kind: 'custom',
    sort: 0,
  };
  state.categories.push(created);
  return { ...created };
}

function addArt(input: AddArtInput): number {
  const title = input.title.trim();
  const content = trimArtContent(input.content);
  if (!title) {
    throw new ApiError({ code: 'VALIDATION', message: 'title must not be empty' });
  }
  if ([...title].length > MAX_TITLE_CHARS) {
    throw new ApiError({
      code: 'VALIDATION',
      message: `title is longer than ${MAX_TITLE_CHARS} characters`,
    });
  }
  if (!content) {
    throw new ApiError({ code: 'VALIDATION', message: 'art text must not be empty' });
  }
  if ([...content].length > MAX_CONTENT_CHARS) {
    throw new ApiError({
      code: 'VALIDATION',
      message: `art text is longer than ${MAX_CONTENT_CHARS} characters`,
    });
  }
  const requested = [...new Set(input.categoryIds)];
  const unknown = requested.filter((id) => !state.categories.some((c) => c.id === id)).sort();
  if (unknown.length > 0) {
    throw new ApiError({
      code: 'VALIDATION',
      message: `unknown categories: ${unknown.join(', ')}`,
    });
  }
  const now = Math.floor(Date.now() / 1000);
  const id = state.nextArtId++;
  state.arts.push({
    id,
    title,
    content,
    author: null,
    copies: 0,
    sourceCopies: 0,
    favorite: false,
    origin: 'local',
    nsfw: input.nsfw,
    createdAt: now,
    addedAt: now,
    categories: requested
      .map((categoryId) => state.categories.find((category) => category.id === categoryId))
      .filter((category): category is CategoryDto => category != null),
  });
  return id;
}

function requireArt(id: number): ArtDto {
  const art = state.arts.find((item) => item.id === id);
  if (!art) {
    throw new ApiError({ code: 'NOT_FOUND', message: `art ${id} not found` });
  }
  return art;
}

function seedStatus(): SeedStatusDto {
  const seeded = state.arts.length;
  const status: SeedStatusDto = { state: seeded > 0 ? 'done' : 'empty', total: seeded, seeded };
  if (seeded > 0) {
    status.seededAt = Math.min(...state.arts.map((art) => art.addedAt));
  }
  return status;
}

/** Mirrors `db::write::update_art`: only the user's own work is editable. */
function updateArt(id: number, input: UpdateArtInput): void {
  const art = requireArt(id);
  if (art.origin !== 'local') {
    throw new ApiError({
      code: 'VALIDATION',
      message: `art ${id} came from the source and cannot be edited`,
    });
  }
  const title = input.title.trim();
  const content = trimArtContent(input.content);
  validateArtText(title, content);
  const requested = [...new Set(input.categoryIds)];
  const unknown = requested.filter((cid) => !state.categories.some((c) => c.id === cid)).sort();
  if (unknown.length > 0) {
    throw new ApiError({
      code: 'VALIDATION',
      message: `unknown categories: ${unknown.join(', ')}`,
    });
  }
  art.title = title;
  art.content = content;
  art.nsfw = input.nsfw;
  art.categories = requested
    .map((cid) => state.categories.find((category) => category.id === cid))
    .filter((category): category is CategoryDto => category != null);
}

/** Mirrors `db::write::delete_art`. */
function deleteArt(id: number): void {
  const art = requireArt(id);
  if (art.origin !== 'local') {
    throw new ApiError({
      code: 'VALIDATION',
      message: `art ${id} came from the source and cannot be deleted`,
    });
  }
  state.arts = state.arts.filter((item) => item.id !== id);
}

/** Shared validation of a title and a body, as in `db::write`. */
function validateArtText(title: string, content: string): void {
  if (!title) {
    throw new ApiError({ code: 'VALIDATION', message: 'title must not be empty' });
  }
  if ([...title].length > MAX_TITLE_CHARS) {
    throw new ApiError({
      code: 'VALIDATION',
      message: `title is longer than ${MAX_TITLE_CHARS} characters`,
    });
  }
  if (!content) {
    throw new ApiError({ code: 'VALIDATION', message: 'art text must not be empty' });
  }
  if ([...content].length > MAX_CONTENT_CHARS) {
    throw new ApiError({
      code: 'VALIDATION',
      message: `art text is longer than ${MAX_CONTENT_CHARS} characters`,
    });
  }
}

/**
 * The demo has no filesystem: the exported document is kept in memory and
 * `import_catalog` merges that document back. The shapes and the merge rules
 * are the Rust ones.
 */
let lastExport: CatalogExport | null = null;

function exportCatalog(): number {
  lastExport = {
    format: 'textdrop-catalog-1',
    schema: 2,
    exportedAt: Math.floor(Date.now() / 1000),
    categories: state.categories.map(({ slug, title, kind, sort }) => ({
      slug,
      title,
      kind,
      sort,
    })),
    arts: state.arts.map((art) => ({
      source: art.origin === 'seed' ? `demo:${art.id}` : null,
      title: art.title,
      content: art.content,
      author: art.author ?? null,
      copies: art.copies,
      sourceCopies: art.sourceCopies,
      favorite: art.favorite,
      origin: art.origin,
      nsfw: art.nsfw,
      createdAt: art.createdAt ?? null,
      addedAt: art.addedAt,
      categorySlugs: art.categories.map((category) => category.slug),
    })),
  };
  return lastExport.arts.length;
}

function importCatalog(): ImportSummaryDto {
  if (!lastExport) {
    throw new ApiError({
      code: 'VALIDATION',
      message: 'not a TextDrop export: nothing was exported in this session',
    });
  }
  let artsAdded = 0;
  let artsUpdated = 0;
  let categoriesAdded = 0;
  for (const category of lastExport.categories) {
    if (!state.categories.some((item) => item.slug === category.slug)) {
      state.categories.push({ ...category, id: state.nextCategoryId++ });
      categoriesAdded += 1;
    }
  }
  for (const art of lastExport.arts) {
    const existing = state.arts.find((item) =>
      art.source != null
        ? item.origin === 'seed' && item.title === art.title && item.content === art.content
        : item.origin === 'local' && item.title === art.title && item.content === art.content,
    );
    if (existing) {
      existing.copies = Math.max(existing.copies, art.copies);
      existing.sourceCopies = Math.max(existing.sourceCopies, art.sourceCopies);
      existing.favorite = existing.favorite || art.favorite;
      artsUpdated += 1;
      continue;
    }
    state.arts.push({
      id: state.nextArtId++,
      title: art.title,
      content: art.content,
      author: art.author ?? null,
      copies: art.copies,
      sourceCopies: art.sourceCopies,
      favorite: art.favorite,
      origin: art.origin,
      nsfw: art.nsfw,
      createdAt: art.createdAt ?? null,
      addedAt: art.addedAt,
      categories: art.categorySlugs
        .map((slug) => state.categories.find((category) => category.slug === slug))
        .filter((category): category is CategoryDto => category != null),
    });
    artsAdded += 1;
  }
  return { artsAdded, artsUpdated, categoriesAdded };
}

/** Command dispatch table. Keys are the Rust command names. */
const HANDLERS: Record<string, (args: Record<string, unknown>) => unknown> = {
  ping: () => 'pong',
  app_version: () => `${__APP_VERSION__} (browser demo)`,
  log_directory: () => '(browser demo: the console)',
  list_categories: () => state.categories.map((category) => ({ ...category })),
  create_category: (args) => createCategory(String(args.title ?? '')),
  search_arts: (args) => search((args.params ?? {}) as SearchParamsDto),
  get_art: (args) => ({ ...requireArt(Number(args.id)) }),
  list_similar: (args) => similar(Number(args.id), Number(args.limit ?? 4)),
  report_copy: (args) => {
    requireArt(Number(args.id)).copies += 1;
    return null;
  },
  add_art: (args) => addArt(args.input as AddArtInput),
  update_art: (args) => {
    updateArt(Number(args.id), args.input as UpdateArtInput);
    return null;
  },
  delete_art: (args) => {
    deleteArt(Number(args.id));
    return null;
  },
  set_favorite: (args) => {
    requireArt(Number(args.id)).favorite = Boolean(args.favorite);
    return null;
  },
  find_duplicate: (args) => {
    const content = trimArtContent(String(args.content ?? ''));
    if (!content) return null;
    return state.arts.find((art) => art.content === content)?.id ?? null;
  },
  export_catalog: () => exportCatalog(),
  import_catalog: () => importCatalog(),
  seed_status: () => seedStatus(),
  seed_run: (): SeedSummaryDto => ({
    inserted: 0,
    updated: state.arts.length,
    total: state.arts.length,
  }),
};

/** Whether the demo backend implements a command. */
export function demoHandles(command: string): boolean {
  return Object.hasOwn(HANDLERS, command);
}

/** Run a command against the in-memory catalog. */
export function demoInvoke<T>(command: string, args: Record<string, unknown> = {}): T {
  const handler = HANDLERS[command];
  if (!handler) {
    throw new ApiError({
      code: 'NOT_RUNNING_IN_DESKTOP',
      message: `command ${command} needs the desktop app`,
    });
  }
  return handler(args) as T;
}

/** Categories of one work, exposed for tests that assert hydration. */
export function demoCategoriesOf(artId: number): CategoryDto[] {
  return categoriesOf(artId);
}
