/**
 * DTO-контракты Rust-бэкенда.
 *
 * Типы зеркалят serde-структуры (`rename_all = "camelCase"`) из
 * `src-tauri/src/services/db/model.rs`. Любое изменение контракта на бэкенде
 * должно сопровождаться правкой здесь — это единственная точка правды.
 */

/** Категория каталога: тег источника (type/region) или пользовательская (custom). */
export interface CategoryDto {
  id: number;
  slug: string;
  title: string;
  /** Природа категории: тип арта, регион-тег источника, пользовательская. */
  kind: 'type' | 'region' | 'custom';
  sort: number;
}

/** Работа каталога в полной форме: контент для `<pre>` и категории-чипы. */
export interface ArtDto {
  id: number;
  title: string;
  content: string;
  author: string | null;
  copies: number;
  nsfw: boolean;
  createdAt: number | null;
  addedAt: number;
  categories: CategoryDto[];
}

/** Параметры выдачи каталога (контракт команды `search_arts`). */
export interface SearchParamsDto {
  query?: string | null;
  categoryId?: number | null;
  /** Сортировка: `popular` (по копированиям) или `new` (по дате добавления). */
  sort?: 'popular' | 'new' | null;
  /** Показывать NSFW-работы: без флага выдача строго безопасная. */
  includeNsfw?: boolean | null;
  limit?: number | null;
  offset?: number | null;
}

/** Страница выдачи: работы + точное общее число совпадений. */
export interface SearchPageDto {
  items: ArtDto[];
  total: number;
}

/** Запрос добавления пользовательской работы. */
export interface AddArtInput {
  title: string;
  content: string;
  categoryIds: number[];
  nsfw: boolean;
}

/** Итог сидирования: сколько добавлено и пропущено как уже существующие. */
export interface SeedSummaryDto {
  inserted: number;
  skipped: number;
  total: number;
}

/** Состояние сидирования для UI (оверлей первого запуска и повторные попытки). */
export interface SeedStatusDto {
  state: 'empty' | 'running' | 'done' | 'error';
  total: number;
  seeded: number;
  lastError: string | null;
  seededAt: number | null;
}

/** Фаза live-события канала `seed`. */
export type SeedEventState = 'started' | 'progress' | 'finished' | 'error';

/** Событие канала `seed` (serde tag = "state"). */
export interface SeedEventDto {
  state: SeedEventState;
  fetched?: number;
  total?: number;
  message?: string;
}

/** Стабильные коды ошибок бэкенда (зеркало `AppError::code()`). */
export const ERROR_CODES = [
  'DB_ERROR',
  'VALIDATION',
  'NOT_FOUND',
  'SEED_NETWORK',
  'SEED_PARSE',
  'INTERNAL',
  'NOT_RUNNING_IN_DESKTOP',
] as const;

/** Код ошибки IPC — элемент {@link ERROR_CODES}. */
export type ErrorCode = (typeof ERROR_CODES)[number];
