/**
 * Encode an art for the game chat.
 *
 * The source and the VALORANT chat expect the art as ONE line separated by
 * spaces: pasted line breaks are eaten by the game and a multi-line paste
 * breaks the drawing. The application stores and renders the art per line
 * (see the line-break reconstruction in the Rust parser) and puts the game
 * payload on the clipboard: lines joined by single spaces, edges trimmed.
 * For block graphics the transformation is reversible in both directions.
 */
export function toGamePayload(content: string): string {
  const lines = content
    .replace(/\r/g, '')
    .split('\n')
    .map((line) => line.trim());
  while (lines.length > 0 && lines[0].trim() === '') {
    lines.shift();
  }
  while (lines.length > 0 && lines[lines.length - 1].trim() === '') {
    lines.pop();
  }
  return lines.join(' ');
}
