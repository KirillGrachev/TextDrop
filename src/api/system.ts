/** Системные команды бэкенда: диагностика IPC и жизненный цикл окна. */
import { invokeCommand } from '@/api/backend';

/** Проверка живости IPC-канала. */
export async function ping(): Promise<string> {
  return invokeCommand<string>('ping');
}

/** Версия бинарника для экрана «О программе». */
export async function appVersion(): Promise<string> {
  return invokeCommand<string>('app_version');
}

/** Показать главное окно: зовём, когда splash дорисован и store гидратирован. */
export async function showMainWindow(): Promise<void> {
  return invokeCommand<void>('show_main_window');
}
