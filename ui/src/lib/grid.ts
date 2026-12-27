// The grid a page lays its widgets on. 12 × 6 is the original landscape grid;
// 6 × 12 and 4 × 8 are native portrait grids.

export type GridName = '12x6' | '18x9' | '24x12' | '6x12' | '4x8';
export const grids: GridName[] = ['12x6', '18x9', '24x12', '6x12', '4x8'];

export interface Grid {
  cols: number;
  rows: number;
}

export function gridOf(name: string | undefined): Grid {
  const [cols, rows] = (grids.includes(name as GridName) ? (name as string) : '12x6').split('x').map(Number);
  return { cols, rows };
}

export function isPortraitGrid(name: string | undefined): boolean {
  const g = gridOf(name);
  return g.rows > g.cols;
}

/** Moves widgets from one grid to another, keeping their place and size on the screen. */
export function rescale<T extends { x: number; y: number; w: number; h: number }>(items: T[], from: Grid, to: Grid) {
  const fx = to.cols / from.cols;
  const fy = to.rows / from.rows;
  for (const it of items) {
    const x = Math.round(it.x * fx);
    const y = Math.round(it.y * fy);
    const right = Math.min(to.cols, Math.max(x + 1, Math.round((it.x + it.w) * fx)));
    const bottom = Math.min(to.rows, Math.max(y + 1, Math.round((it.y + it.h) * fy)));
    it.x = Math.min(x, to.cols - 1);
    it.y = Math.min(y, to.rows - 1);
    it.w = right - it.x;
    it.h = bottom - it.y;
  }
}
