/** Category commands: dictionaries for chips and the Add screen. */
import { invokeCommand } from '@/api/backend';
import type { CategoryDto } from '@/api/contracts';

/** Every catalog category (source tags plus user ones). */
export async function listCategories(): Promise<CategoryDto[]> {
  return invokeCommand<CategoryDto[]>('list_categories');
}

/** Create a user category; an existing slug is returned unchanged. */
export async function createCategory(title: string): Promise<CategoryDto> {
  return invokeCommand<CategoryDto>('create_category', { title });
}
