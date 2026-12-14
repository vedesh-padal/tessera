/** Code LOD card metrics mirrored from `tess-layout::code` (`09 §5.3`). */
export const CODE_FONT_WORLD = 7;
export const CODE_LINE_HEIGHT_WORLD = 9;
export const CODE_TITLE_ROW_WORLD = 24;
export const CODE_PADDING_X_WORLD = 8;
export const CODE_PADDING_Y_WORLD = 6;
export const CODE_GUTTER_GAP_WORLD = 8;
export const CODE_MONO_EM = 0.62;
export const CODE_CHAR_WIDTH_WORLD = CODE_FONT_WORLD * CODE_MONO_EM;
export const CODE_MIN_FONT_PX = 9;
export const CODE_MIN_LINE_HEIGHT_PX = 10;

/** Screen-space code font: round(7 world px * zoom), clamped to ≥ 9 px. */
export function codeFontPx(zoom: number): number {
  const safe = Number.isFinite(zoom) ? Math.max(0, zoom) : 0;
  return Math.max(CODE_MIN_FONT_PX, Math.round(CODE_FONT_WORLD * safe));
}

/** Screen-space line height: round(9 world px * zoom). */
export function codeLineHeightPx(zoom: number): number {
  const safe = Number.isFinite(zoom) ? Math.max(0, zoom) : 0;
  return Math.round(CODE_LINE_HEIGHT_WORLD * safe);
}

/** `09 §5.3`: code lines are hidden below 10 px screen line height. */
export function codeLinesVisible(zoom: number): boolean {
  return codeLineHeightPx(zoom) >= CODE_MIN_LINE_HEIGHT_PX;
}

/** Digit width of the absolute 1-based gutter numbers for a snippet. */
export function gutterDigits(startLine: number, lineCount: number): number {
  const start = Math.max(1, Math.floor(startLine));
  const last = Math.max(start, start + Math.max(0, Math.floor(lineCount) - 1));
  return String(last).length;
}

export function gutterWidthWorld(startLine: number, lineCount: number): number {
  return gutterDigits(startLine, lineCount) * CODE_CHAR_WIDTH_WORLD;
}
