<script lang="ts">
  let {
    data = [],
    color = 'var(--accent)',
    min = 0,
    max,
    id,
  }: {
    data?: number[];
    color?: string;
    min?: number;
    max?: number;
    id?: string;
  } = $props();

  const fallbackId = Math.random().toString(36).slice(2, 10);
  const gradId = $derived(`sp-grad-${id ?? fallbackId}`);

  const clean = $derived(data.filter((v) => Number.isFinite(v)));

  const paths = $derived.by(() => {
    const pts = clean;
    if (pts.length < 2) {
      return {
        hasSeries: false,
        line: 'M 0 29 L 100 29',
        area: 'M 0 29 L 100 29 L 100 32 L 0 32 Z',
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

    return {
      hasSeries: true,
      line: d,
      area: `${d} L 100 32 L 0 32 Z`,
    };
  });
</script>

<svg class="sparkline" viewBox="0 0 100 32" preserveAspectRatio="none" aria-hidden="true">
  <defs>
    <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
      <stop offset="0%" stop-color={color} stop-opacity={paths.hasSeries ? '0.38' : '0.12'} />
      <stop offset="100%" stop-color={color} stop-opacity="0" />
    </linearGradient>
  </defs>
  <path d={paths.area} fill="url(#{gradId})" />
  <path
    d={paths.line}
    fill="none"
    stroke={color}
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-linejoin="round"
    stroke-opacity={paths.hasSeries ? '0.95' : '0.35'}
    vector-effect="non-scaling-stroke"
  />
</svg>

<style>
  .sparkline {
    display: block;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }
</style>
