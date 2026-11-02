/**
 * Форматирование счётчиков для карточек: 950 -> «950», 12400 -> «12.4k».
 * Один знак после точки отбрасывается, если это ноль: 12000 -> «12k».
 */
export function formatCount(value: number): string {
  if (!Number.isFinite(value) || value < 0) {
    return '0';
  }
  if (value < 1000) {
    return String(Math.round(value));
  }
  if (value < 1_000_000) {
    return compact(value / 1000, 'k');
  }
  return compact(value / 1_000_000, 'M');
}

function compact(value: number, suffix: string): string {
  const rounded = Math.round(value * 10) / 10;
  const text = rounded % 1 === 0 ? String(rounded) : rounded.toFixed(1);
  return `${text}${suffix}`;
}
