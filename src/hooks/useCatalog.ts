import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';

import {
  deleteArt,
  getArt,
  listSimilar,
  reportCopy,
  searchArts,
  setFavorite,
  updateArt,
} from '@/api/arts';
import { listCategories } from '@/api/categories';
import type { SearchParamsDto, UpdateArtInput } from '@/api/contracts';

/** Catalog query keys: shared so seeding and copying can invalidate them. */
export const catalogKeys = {
  categories: ['categories'] as const,
  searchRoot: ['arts'] as const,
  search: (params: SearchParamsDto) => ['arts', params] as const,
  art: (id: number) => ['art', id] as const,
  similar: (id: number) => ['art', id, 'similar'] as const,
};

/** Category dictionary: catalog chips and the Add screen selection. */
export function useCategories() {
  return useQuery({
    queryKey: catalogKeys.categories,
    queryFn: listCategories,
  });
}

/** Catalog page for the screen parameters (search, chip, ordering, NSFW). */
export function useArtsSearch(params: SearchParamsDto) {
  return useQuery({
    queryKey: catalogKeys.search(params),
    queryFn: () => searchArts(params),
    placeholderData: (previous) => previous,
  });
}

/**
 * Full card of one work.
 *
 * `enabled` guards against a malformed route parameter: without it an URL like
 * `/art/abc` produced a real IPC round trip for id -1 and a NOT_FOUND toast.
 */
export function useArt(id: number) {
  return useQuery({
    queryKey: catalogKeys.art(id),
    queryFn: () => getArt(id),
    enabled: isValidId(id),
    retry: false,
  });
}

/** Similar works for a card. */
export function useSimilar(id: number, limit = 4) {
  return useQuery({
    queryKey: catalogKeys.similar(id),
    queryFn: () => listSimilar(id, limit),
    enabled: isValidId(id),
  });
}

/** Whether a route parameter is a usable database id. */
export function isValidId(id: number): boolean {
  return Number.isInteger(id) && id > 0;
}

/**
 * Report a successful clipboard write and refresh what the user can see.
 *
 * The counter lives in the database, so the increment stayed invisible for the
 * rest of the session: both the card and the catalog rail kept the number they
 * were mounted with. Invalidating the card and every search page fixes both.
 */
export function useReportCopy() {
  const queryClient = useQueryClient();

  return useMutation({
    mutationFn: (id: number) => reportCopy(id),
    onSuccess: (_result, id) => {
      void queryClient.invalidateQueries({ queryKey: catalogKeys.art(id) });
      void queryClient.invalidateQueries({ queryKey: catalogKeys.searchRoot });
    },
  });
}

/** Everything a write has to refresh: the card, the pages and the rail. */
function useInvalidateArt() {
  const queryClient = useQueryClient();
  return (id: number) => {
    void queryClient.invalidateQueries({ queryKey: catalogKeys.art(id) });
    void queryClient.invalidateQueries({ queryKey: catalogKeys.searchRoot });
  };
}

/** Mark or unmark a favourite, then refresh what the user can see. */
export function useSetFavorite() {
  const invalidate = useInvalidateArt();
  return useMutation({
    mutationFn: ({ id, favorite }: { id: number; favorite: boolean }) => setFavorite(id, favorite),
    onSuccess: (_result, variables) => invalidate(variables.id),
  });
}

/** Edit a work the user added. */
export function useUpdateArt() {
  const invalidate = useInvalidateArt();
  return useMutation({
    mutationFn: ({ id, input }: { id: number; input: UpdateArtInput }) => updateArt(id, input),
    onSuccess: (_result, variables) => invalidate(variables.id),
  });
}

/** Delete a work the user added and drop it from every cached page. */
export function useDeleteArt() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: number) => deleteArt(id),
    onSuccess: (_result, id) => {
      queryClient.removeQueries({ queryKey: catalogKeys.art(id) });
      void queryClient.invalidateQueries({ queryKey: catalogKeys.searchRoot });
    },
  });
}
