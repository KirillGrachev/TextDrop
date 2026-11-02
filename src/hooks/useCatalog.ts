import { useQuery } from '@tanstack/react-query';

import { getArt, listSimilar, searchArts } from '@/api/arts';
import { listCategories } from '@/api/categories';
import type { SearchParamsDto } from '@/api/contracts';

/** Ключи запросов каталога: единые для инвалидации после сида/копирования. */
export const catalogKeys = {
  categories: ['categories'] as const,
  search: (params: SearchParamsDto) => ['arts', params] as const,
  art: (id: number) => ['art', id] as const,
  similar: (id: number) => ['art', id, 'similar'] as const,
};

/** Словарь категорий: чипы каталога и выбор при добавлении. */
export function useCategories() {
  return useQuery({
    queryKey: catalogKeys.categories,
    queryFn: listCategories,
  });
}

/** Выдача каталога по параметрам экрана (поиск, чип, сортировка, NSFW). */
export function useArtsSearch(params: SearchParamsDto) {
  return useQuery({
    queryKey: catalogKeys.search(params),
    queryFn: () => searchArts(params),
    placeholderData: (previous) => previous,
  });
}

/** Полная карточка работы. */
export function useArt(id: number) {
  return useQuery({
    queryKey: catalogKeys.art(id),
    queryFn: () => getArt(id),
    retry: false,
  });
}

/** Похожие работы карточки. */
export function useSimilar(id: number) {
  return useQuery({
    queryKey: catalogKeys.similar(id),
    queryFn: () => listSimilar(id, 4),
  });
}
