/** Команды категорий: словари для чипов каталога и селектов добавления. */
import { invokeCommand } from '@/api/backend';
import type { CategoryDto } from '@/api/contracts';

/** Все категории каталога (теги источника + пользовательские). */
export async function listCategories(): Promise<CategoryDto[]> {
  return invokeCommand<CategoryDto[]>('list_categories');
}
