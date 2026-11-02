import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

/** Сборка className: clsx-условия + разрешение конфликтов Tailwind-классов. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
