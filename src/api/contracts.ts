/**
 * DTO contracts of the Rust backend.
 *
 * These types mirror the serde structures (`rename_all = "camelCase"`) in
 * `src-tauri/catalog/src/db/model.rs` and `src-tauri/catalog/src/seed/model.rs`.
 * Those files and this one are the only places the contract exists;
 * `scripts/check-contracts.mjs` fails the build when they drift.
 */

/** What a category is: a source art type, a source region tag, or user-made. */
export type CategoryKind = 'type' | 'region' | 'custom';

/** Catalog ordering. */
export type SortOrder = 'popular' | 'new' | 'title';

/** Where a work came from: the source seed or the user's own collection. */
export type ArtOrigin = 'seed' | 'local';

/** A catalog category: a source tag (type/region) or a user one (custom). */
export interface CategoryDto {
  id: number;
  slug: string;
  title: string;
  kind: CategoryKind;
  sort: number;
}

/** A work in full form: content for `<pre>` plus its category chips. */
export interface ArtDto {
  id: number;
  title: string;
  content: string;
  author: string | null;
  /** Copies made in this installation. Never overwritten by a seed run. */
  copies: number;
  /** Copy counter published by the source; 0 for the user's own work. */
  sourceCopies: number;
  /** Marked as a favourite by the user. */
  favorite: boolean;
  origin: ArtOrigin;
  nsfw: boolean;
  createdAt: number | null;
  addedAt: number;
  categories: CategoryDto[];
}

/** Catalog query parameters (the `search_arts` command contract). */
export interface SearchParamsDto {
  query?: string | null;
  categoryId?: number | null;
  /** Substring of the author name, case-folded like `query`. */
  author?: string | null;
  /** Restrict to seeded or to the user's own work. */
  origin?: ArtOrigin | null;
  /** Only favourites when true. */
  favorite?: boolean | null;
  sort?: SortOrder | null;
  /** Include NSFW work. Without the flag the result set is strictly safe. */
  includeNsfw?: boolean | null;
  limit?: number | null;
  offset?: number | null;
}

/** One page of results plus the exact total number of matches. */
export interface SearchPageDto {
  items: ArtDto[];
  total: number;
}

/** Request to add a user work. */
export interface AddArtInput {
  title: string;
  content: string;
  categoryIds: number[];
  nsfw: boolean;
}

/** Request to edit a user work. Seeded rows are refused by the backend. */
export interface UpdateArtInput {
  title: string;
  content: string;
  categoryIds: number[];
  nsfw: boolean;
}

/** A category in an export: identity is the slug, not the local id. */
export interface ExportCategory {
  slug: string;
  title: string;
  kind: CategoryKind;
  sort: number;
}

/** A work in an export, identified by `source` or by title and content. */
export interface ExportArt {
  source?: string | null;
  title: string;
  content: string;
  author?: string | null;
  copies: number;
  sourceCopies: number;
  favorite: boolean;
  origin: ArtOrigin;
  nsfw: boolean;
  createdAt?: number | null;
  addedAt: number;
  categorySlugs: string[];
}

/** A portable snapshot of the whole collection. */
export interface CatalogExport {
  format: string;
  schema: number;
  exportedAt: number;
  categories: ExportCategory[];
  arts: ExportArt[];
}

/** Outcome of an import: what landed and what was already there. */
export interface ImportSummaryDto {
  artsAdded: number;
  artsUpdated: number;
  categoriesAdded: number;
}

/** Seeding outcome: how many works were added and how many refreshed. */
export interface SeedSummaryDto {
  inserted: number;
  updated: number;
  total: number;
}

/** Seeding phase as reported to the UI. */
export type SeedState = 'empty' | 'running' | 'done' | 'error';

/**
 * Seeding status for the UI (first-run overlay and retry banner).
 * `lastError` and `seededAt` are omitted by the backend when absent.
 */
export interface SeedStatusDto {
  state: SeedState;
  total: number;
  seeded: number;
  lastError?: string;
  seededAt?: number;
}

/** Phase of a live `seed` channel event. */
export type SeedEventState = 'started' | 'progress' | 'finished' | 'error';

/** A live event on the `seed` channel; absent fields are omitted. */
export interface SeedEventDto {
  state: SeedEventState;
  fetched?: number;
  total?: number;
  message?: string;
}

/** Stable backend error codes (mirrors `AppError::code()` plus the bridge code). */
export const ERROR_CODES = [
  'DB_ERROR',
  'VALIDATION',
  'NOT_FOUND',
  'SEED_NETWORK',
  'SEED_PARSE',
  'INTERNAL',
  'NOT_RUNNING_IN_DESKTOP',
] as const;

/** An IPC error code — a member of {@link ERROR_CODES}. */
export type ErrorCode = (typeof ERROR_CODES)[number];

/** Page size the catalog screen asks for; mirrors the backend default. */
export const PAGE_SIZE = 48;
