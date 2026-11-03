/**
 * Кодирование арта для игрового чата.
 *
 * Источник и чат VALORANT ожидают арт ОДНОЙ строкой, разделённой пробелами:
 * переносы при вставке в игру съедаются, и многострочная вставка ломает рисунок.
 * Приложение хранит и показывает арт построчно (см. реконструкцию переносов
 * в Rust-парсере), а в буфер обмена отдаёт игровой payload: строки, склеенные
 * одиночными пробелами (края строк не значимы в игровом payload). Для блочной графики это обратимо в обе стороны.
 */
export function toGamePayload(content: string): string {
  const lines = content.replace(/\r/g, '').split('\n').map((line) => line.trim());
  while (lines.length > 0 && lines[0].trim() === '') {
    lines.shift();
  }
  while (lines.length > 0 && lines[lines.length - 1].trim() === '') {
    lines.pop();
  }
  return lines.join(' ');
}
