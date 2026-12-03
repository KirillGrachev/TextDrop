/** Catalog commands: page, card, similar work, copying, adding. */
import { invokeCommand } from '@/api/backend';
import type {
  AddArtInput,
  ArtDto,
  SearchPageDto,
  SearchParamsDto,
  UpdateArtInput,
} from '@/api/contracts';

/** A page of results with filters: search, category, ordering, NSFW gate. */
export async function searchArts(params: SearchParamsDto): Promise<SearchPageDto> {
  return invokeCommand<SearchPageDto>('search_arts', { params });
}

/** Full card of one work by id. */
export async function getArt(id: number): Promise<ArtDto> {
  return invokeCommand<ArtDto>('get_art', { id });
}

/** Similar work: shared source categories. */
export async function listSimilar(id: number, limit = 4): Promise<ArtDto[]> {
  return invokeCommand<ArtDto[]>('list_similar', { id, limit });
}

/** Increment the copy counter after a successful clipboard write. */
export async function reportCopy(id: number): Promise<void> {
  return invokeCommand<void>('report_copy', { id });
}

/** Add a user work to the local collection. */
export async function addArt(input: AddArtInput): Promise<number> {
  return invokeCommand<number>('add_art', { input });
}

/** Edit a work the user added. Seeded work is refused by the backend. */
export async function updateArt(id: number, input: UpdateArtInput): Promise<void> {
  return invokeCommand<void>('update_art', { id, input });
}

/** Delete a work the user added, with its category links. */
export async function deleteArt(id: number): Promise<void> {
  return invokeCommand<void>('delete_art', { id });
}

/** Mark or unmark a favourite; a catalog refresh never clears it. */
export async function setFavorite(id: number, favorite: boolean): Promise<void> {
  return invokeCommand<void>('set_favorite', { id, favorite });
}

/** Id of an existing work with the same text, if any. */
export async function findDuplicate(content: string): Promise<number | null> {
  return invokeCommand<number | null>('find_duplicate', { content });
}
