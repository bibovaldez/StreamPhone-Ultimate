<script lang="ts">
  import { t } from './strings';
  import Backdrop from './Backdrop.svelte';
  import Overlay from './Overlay.svelte';
  import { applyTheme, resolveTheme, themeVars, widgetVars, type Theme, type ThemeDef } from './theme';
  import type { PageDef } from './types';
  import { widgets } from './widgets';
  import { gridOf } from './grid';

  let {
    page,
    active,
    theme,
    themes,
  }: { page: PageDef; active: boolean; theme: Theme; themes: Record<string, ThemeDef> } = $props();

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
  const freeform = $derived(page.layout === 'freeform');

  function cellStyle(w: import('./types').WidgetDef) {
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
  style="{freeform ? '' : `grid-template-columns:repeat(${grid.cols},minmax(0,1fr));grid-template-rows:repeat(${grid.rows},minmax(0,1fr));`}{own ? themeVars(look) : ''}"
>
  {#if own}
    <Backdrop background={look.background} scene={look.fx.scene} motion={look.fx.motion && active} />
    <Overlay kind={look.fx.overlay} motion={look.fx.motion && active} />
  {/if}
  {#if active}
    {#each page.widgets as w (w.id)}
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
    padding-left: max(2.5vmin, env(safe-area-inset-left));
    padding-right: max(2.5vmin, env(safe-area-inset-right));
    color: var(--text);
    font-family: var(--font);
    text-shadow: var(--glow, none);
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
