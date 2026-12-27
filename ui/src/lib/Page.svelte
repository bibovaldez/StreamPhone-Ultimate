<script lang="ts">
  import { t } from './strings';
  import Backdrop from './Backdrop.svelte';
  import Overlay from './Overlay.svelte';
  import { applyTheme, resolveTheme, themeVars, widgetVars, type Theme, type ThemeDef } from './theme';
  import type { PageDef, WidgetDef } from './types';
  import { widgets } from './widgets';
  import { gridOf, isPortraitGrid } from './grid';

  let {
    page,
    active,
    visible = true,
    theme,
    themes,
    orientation = 'auto',
    hasStatusBar = false,
  }: {
    page: PageDef;
    active: boolean;
    visible?: boolean;
    theme: Theme;
    themes: Record<string, ThemeDef>;
    orientation?: 'auto' | 'portrait' | 'landscape';
    hasStatusBar?: boolean;
  } = $props();

  let viewportPortrait = $state(
    typeof window !== 'undefined' ? window.innerHeight > window.innerWidth : false,
  );
  $effect(() => {
    if (typeof window === 'undefined') return;
    const update = () => {
      viewportPortrait = window.innerHeight > window.innerWidth;
    };
    window.addEventListener('resize', update);
    return () => window.removeEventListener('resize', update);
  });

  // A page may switch to another theme and/or bring its own wallpaper. Its
  // theme replaces the global one outright (no half-inherited glass or
  // wallpaper); a wallpaper alone keeps the global theme.
  const own = $derived(page.theme != null || page.background !== undefined);
  const look = $derived.by(() => {
    if (!own) return theme;
    const themed = page.theme != null ? resolveTheme(page.theme, themes) : theme;
    return page.background !== undefined ? applyTheme(themed, { background: page.background }, themes) : themed;
  });
  const grid = $derived(gridOf(page.grid));
  const nativePortrait = $derived(isPortraitGrid(page.grid));
  const freeform = $derived(page.layout === 'freeform');
  // In portrait orientation (when not forcing sideways landscape and the page
  // uses a landscape grid), automatically reflow widgets into a vertical bento stack.
  const portraitStack = $derived(
    viewportPortrait && orientation !== 'landscape' && !nativePortrait && !freeform,
  );

  const orderedWidgets = $derived.by(() => {
    if (!portraitStack) return page.widgets;
    return [...page.widgets].sort((a, b) => a.y - b.y || a.x - b.x);
  });

  const FULL_WIDTH_TYPES = new Set([
    'media',
    'metrics',
    'deck',
    'taskbar',
    'visualizer',
    'soundboard',
    'notifications',
    'controls',
    'processes',
    'ai',
    'ai-quota',
    'models',
  ]);

  function wantsFullWidth(w: WidgetDef): boolean {
    if (FULL_WIDTH_TYPES.has(w.type)) return true;
    // Clock with status strip, embedded weather, or world clocks needs full width so text never truncates.
    if (
      w.type === 'clock' &&
      (w.config?.statusStrip === true || w.config?.weather === true || w.config?.showWorldClocks === true)
    ) {
      return true;
    }
    return w.w / grid.cols >= 0.45;
  }

  function portraitMinHeight(w: WidgetDef): string {
    const ratioH = w.h / grid.rows;
    if (w.type === 'metrics') return '56vmin';
    if (w.type === 'media') return '44vmin';
    if (w.type === 'deck') return '30vmin';
    if (w.type === 'taskbar') return '18vmin';
    if (w.type === 'weather') return '48vmin';
    if (w.type === 'clock') {
      const rich = w.config?.weather === true && w.config?.showWorldClocks === true;
      if (rich) return '46vmin';
      return w.config?.statusStrip || w.config?.weather || w.config?.showWorldClocks ? '36vmin' : '26vmin';
    }
    if (w.type === 'ai-quota') return '22vmin';
    if (w.type === 'onair') return '25vmin';
    if (w.type === 'ai') return '34vmin';
    const est = Math.max(26, Math.min(58, Math.round(ratioH * 72)));
    return `${est}vmin`;
  }

  // Compute portrait spans so a half-width card is NEVER stranded alone on a row
  // with an empty right column next to it.
  const portraitMeta = $derived.by(() => {
    const map = new Map<string, { full: boolean; minH: string }>();
    if (!portraitStack) return map;
    const list = orderedWidgets;
    let i = 0;
    while (i < list.length) {
      const curr = list[i];
      const currFull = wantsFullWidth(curr);
      if (currFull) {
        map.set(curr.id, { full: true, minH: portraitMinHeight(curr) });
        i += 1;
      } else {
        const next = list[i + 1];
        if (next && !wantsFullWidth(next)) {
          const sharedH = portraitMinHeight(curr);
          map.set(curr.id, { full: false, minH: sharedH });
          map.set(next.id, { full: false, minH: portraitMinHeight(next) });
          i += 2;
        } else {
          // Promote orphan compact widget to full width so there is zero wasted empty column.
          map.set(curr.id, { full: true, minH: portraitMinHeight(curr) });
          i += 1;
        }
      }
    }
    return map;
  });

  function cellStyle(w: WidgetDef) {
    if (portraitStack) {
      const sp = portraitMeta.get(w.id) ?? { full: true, minH: '28vmin' };
      return `grid-column:${sp.full ? '1 / -1' : 'span 1'};min-height:${sp.minH};${widgetVars(look, w.style)}`;
    }
    if (freeform) {
      const f = w.freeform ?? {
        x: (w.x / grid.cols) * 100,
        y: (w.y / grid.rows) * 100,
        w: (w.w / grid.cols) * 100,
        h: (w.h / grid.rows) * 100,
      };
      return `position:absolute;left:${f.x}%;top:${f.y}%;width:${f.w}%;height:${f.h}%;${widgetVars(look, w.style)}`;
    }
    return `grid-column:${w.x + 1} / span ${w.w};grid-row:${w.y + 1} / span ${w.h};${widgetVars(look, w.style)}`;
  }
</script>

<section
  class="page"
  class:freeform
  class:portrait-stack={portraitStack}
  class:has-status-bar={hasStatusBar}
  style="{freeform || portraitStack ? '' : `grid-template-columns:repeat(${grid.cols},minmax(0,1fr));grid-template-rows:repeat(${grid.rows},minmax(0,1fr));`}{own ? themeVars(look) : ''}"
>
  {#if own}
    <Backdrop background={look.background} scene={look.fx.scene} motion={look.fx.motion && visible} />
    <Overlay kind={look.fx.overlay} motion={look.fx.motion && visible} />
  {/if}
  {#if active}
    {#each orderedWidgets as w (w.id)}
      {@const Widget = widgets[w.type]}
      <div class="cell" style={cellStyle(w)}>
        {#if Widget}
          <Widget def={w} {grid} />
        {:else}
          <div class="card unknown">{t('Neznámý widget')}: {w.type}</div>
        {/if}
      </div>
    {/each}
  {/if}
</section>

<style>
  .page {
    position: relative;
    flex: 0 0 100%;
    height: 100%;
    scroll-snap-align: start;
    scroll-snap-stop: always;
    display: grid;
    grid-gap: var(--gap);
    padding: 2.5vmin 2.5vmin 4.5vmin;
    padding-top: max(2.5vmin, env(safe-area-inset-top));
    padding-left: max(2.5vmin, env(safe-area-inset-left));
    padding-right: max(2.5vmin, env(safe-area-inset-right));
    padding-bottom: max(4.5vmin, env(safe-area-inset-bottom));
    color: var(--text);
    font-family: var(--font);
    text-shadow: var(--glow, none);
  }
  .page.has-status-bar {
    padding-top: max(6.8vmin, calc(env(safe-area-inset-top) + 6vmin));
  }
  .page.portrait-stack {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    grid-auto-rows: max-content;
    align-content: start;
    overflow-y: auto;
    overflow-x: hidden;
    -webkit-overflow-scrolling: touch;
    scrollbar-width: none;
    padding-bottom: max(12vmin, calc(env(safe-area-inset-bottom) + 8vmin));
  }
  .page.portrait-stack::-webkit-scrollbar {
    display: none;
  }
  .cell {
    position: relative;
    z-index: 1;
    min-width: 0;
    min-height: 0;
    display: grid;
    color: var(--text);
  }
  .unknown {
    display: grid;
    place-items: center;
    color: var(--mute);
  }
</style>
