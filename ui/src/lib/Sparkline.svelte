<script lang="ts">
  let {
    data = [],
    color = 'var(--accent)',
    min = 0,
    max,
    id,
    showGrid = false,
    showDot = true,
    mode = 'area',
  }: {
    data?: number[];
    color?: string;
    min?: number;
    max?: number;
    id?: string;
    showGrid?: boolean;
    showDot?: boolean;
    mode?: 'area' | 'bars';
  } = $props();

  const fallbackId = Math.random().toString(36).slice(2, 10);
  const gradId = $derived(`sp-grad-${id ?? fallbackId}`);

  const clean = $derived(data.filter((v) => Number.isFinite(v)));

  const bars = $derived.by(() => {
    if (mode !== 'bars') return [] as { x: number; y: number; w: number; h: number; opacity: number }[];
    const count = 28;
    const src = clean.length ? clean.slice(-count) : Array(count).fill(0);
    const pad = count - src.length;
    const pts = pad > 0 ? [...Array(pad).fill(0), ...src] : src;
    const lo = Number.isFinite(min) ? min : 0;
    const peak = Math.max(...pts, 1);
    const hi = max != null && Number.isFinite(max) ? Math.max(lo + 1e-6, max) : Math.max(lo + 1, peak * 1.12);
    const span = hi - lo;
    const step = 100 / count;
    const bw = step * 0.58;
    return pts.map((v, i) => {
      const norm = Math.max(0.08, Math.min(1, (v - lo) / span));
      const h = norm * 28;
      return {
        x: i * step + (step - bw) / 2,
        y: 32 - h,
        w: bw,
        h,
        opacity: 0.32 + (i / count) * 0.62,
      };
    });
  });

  const paths = $derived.by(() => {
    const pts = clean;
    if (pts.length < 2) {
      return {
        hasSeries: false,
        line: 'M 0 29 L 100 29',
        area: 'M 0 29 L 100 29 L 100 32 L 0 32 Z',
        lastX: 100,
        lastY: 29,
      };
    }

    const lo = Number.isFinite(min) ? min : 0;
    const peak = Math.max(...pts);
    const hi =
      max != null && Number.isFinite(max)
        ? Math.max(lo + 1e-6, max)
        : Math.max(lo + 1, peak * 1.12);
    const span = hi - lo;

    const coords = pts.map((v, i) => {
      const x = (i / (pts.length - 1)) * 100;
      const norm = Math.max(0, Math.min(1, (v - lo) / span));
      const y = 30 - norm * 27;
      return { x, y };
    });

    let d = `M ${coords[0].x.toFixed(2)} ${coords[0].y.toFixed(2)}`;
    if (coords.length === 2) {
      d += ` L ${coords[1].x.toFixed(2)} ${coords[1].y.toFixed(2)}`;
    } else {
      const mid0x = (coords[0].x + coords[1].x) / 2;
      const mid0y = (coords[0].y + coords[1].y) / 2;
      d += ` L ${mid0x.toFixed(2)} ${mid0y.toFixed(2)}`;
      for (let i = 1; i < coords.length - 1; i++) {
        const mx = (coords[i].x + coords[i + 1].x) / 2;
        const my = (coords[i].y + coords[i + 1].y) / 2;
        d += ` Q ${coords[i].x.toFixed(2)} ${coords[i].y.toFixed(2)} ${mx.toFixed(2)} ${my.toFixed(2)}`;
      }
      const last = coords[coords.length - 1];
      d += ` L ${last.x.toFixed(2)} ${last.y.toFixed(2)}`;
    }

    const last = coords[coords.length - 1];
    return {
      hasSeries: true,
      line: d,
      area: `${d} L 100 32 L 0 32 Z`,
      lastX: last.x,
      lastY: last.y,
    };
  });
</script>

<svg class="sparkline" viewBox="0 0 100 32" preserveAspectRatio="none" aria-hidden="true">
  {#if mode === 'bars'}
    {#each bars as b}
      <rect x={b.x} y={b.y} width={b.w} height={b.h} rx="0.6" fill={color} opacity={b.opacity} />
    {/each}
  {:else}
    <defs>
      <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
        <stop offset="0%" stop-color={color} stop-opacity={paths.hasSeries ? '0.42' : '0.12'} />
        <stop offset="100%" stop-color={color} stop-opacity="0" />
      </linearGradient>
    </defs>
    {#if showGrid}
      <line class="grid-line" x1="0" y1="9" x2="100" y2="9" />
      <line class="grid-line" x1="0" y1="19.5" x2="100" y2="19.5" />
      <line class="grid-line" x1="0" y1="30" x2="100" y2="30" />
    {/if}
    <path d={paths.area} fill="url(#{gradId})" />
    <path
      d={paths.line}
      fill="none"
      stroke={color}
      stroke-width="1.8"
      stroke-linecap="round"
      stroke-linejoin="round"
      stroke-opacity={paths.hasSeries ? '0.96' : '0.35'}
      vector-effect="non-scaling-stroke"
    />
    {#if showDot && paths.hasSeries}
      <circle cx={paths.lastX} cy={paths.lastY} r="2.2" fill={color} opacity="0.28" />
      <circle cx={paths.lastX} cy={paths.lastY} r="1.2" fill={color} />
    {/if}
  {/if}
</svg>

<style>
  .sparkline {
    display: block;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }
  .grid-line {
    stroke: var(--line, rgba(255, 255, 255, 0.1));
    stroke-width: 0.7;
    stroke-dasharray: 2 2;
    opacity: 0.45;
    vector-effect: non-scaling-stroke;
  }
</style>
