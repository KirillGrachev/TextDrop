import { clsx, type ClassValue } from 'clsx';
import { twMerge } from 'tailwind-merge';

/** Build a className: clsx conditionals plus Tailwind conflict resolution. */
export function cn(...inputs: ClassValue[]): string {
  return twMerge(clsx(inputs));
}
