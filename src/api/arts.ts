/** Команды каталога: выдача, карточка, похожие, копирование, добавление. */
import { invokeCommand } from '@/api/backend';
import type { AddArtInput, ArtDto, SearchPageDto, SearchParamsDto } from '@/api/contracts';

/** Страница выдачи с фильтрами: поиск, категория, сортировка, NSFW-гейт. */
export async function searchArts(params: SearchParamsDto): Promise<SearchPageDto> {
  return invokeCommand<SearchPageDto>('search_arts', { params });
}

/** Полная карточка работы по id. */
export async function getArt(id: number): Promise<ArtDto> {
  return invokeCommand<ArtDto>('get_art', { id });
}

/** Похожие работы: пересечение категорий источника. */
export async function listSimilar(id: number, limit = 4): Promise<ArtDto[]> {
  return invokeCommand<ArtDto[]>('list_similar', { id, limit });
}

/** Инкремент счётчика копирований после успешной записи в буфер обмена. */
export async function reportCopy(id: number): Promise<void> {
  return invokeCommand<void>('report_copy', { id });
}

/** Добавить пользовательскую работу в локальную коллекцию. */
export async function addArt(input: AddArtInput): Promise<number> {
  return invokeCommand<number>('add_art', { input });
}
