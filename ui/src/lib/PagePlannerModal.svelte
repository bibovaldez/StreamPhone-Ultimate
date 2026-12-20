<script lang="ts">
  import { Check, LayoutGrid, Plus, Sparkles, X } from '@lucide/svelte';
  import { packs, splitSwatch, swatchAt } from './deckstyle';
  import {
    getKeyGrids,
    getTemplates,
    gridOf,
    instantiateTemplatePage,
    rescale,
    validatePageLayout,
    type Template,
    type TranslateFn,
  } from './templates';
  import { palette } from './theme';
  import type { DeckButton, PageDef, WidgetDef } from './types';

  type GridName = '12x6' | '18x9' | '24x12';
  type PlannerTab = 'all' | 'dashboards' | 'media-controls' | 'work-dev' | 'grids' | 'blank';

  const FALLBACK_EN: Record<string, string> = {
    'Plánovač stránky': 'Page Planner',
    'Vyber šablonu nebo prázdnou stránku, uprav mřížku a vytvoř rozložení.':
      'Choose a template or blank canvas, tune grid density, and preview before creating.',
    'Vše': 'All',
    'Přehledy': 'Dashboards',
    'Média a ovládání': 'Media & Controls',
    'Práce a vývoj': 'Work & Dev',
    'Mřížky tlačítek': 'Key Grids',
    'Prázdná': 'Blank',
    'Prázdná stránka': 'Blank Page',
    'Poskládej si ji od začátku.': 'Start with an empty canvas and add widgets manually.',
    'Název stránky': 'Page Name',
    'Kategorie / složka': 'Category / Folder',
    'např. Přehledy, Média': 'e.g. Dashboards, Media',
    'Mřížka stránky': 'Grid Density',
    'Vzhled stránky': 'Page Theme',
    'Jako ostatní': 'Global (follow app theme)',
    'Widgety na stránce': 'Widgets Included',
    'Živý náhled rozložení': 'Live Layout Blueprint',
    'Rozvržení v pořádku': 'Layout valid',
    'Překrytí nebo mimo mřížku': 'Overlap or out of bounds',
    'Vytvořit stránku': 'Create Page',
    'Zrušit': 'Cancel',
    'Nová stránka': 'New Page',
    'Prázdné plátno': 'Empty canvas ({cols} × {rows})',
  };

  function defaultTr(key: string, values?: Record<string, string | number>): string {
    let text = FALLBACK_EN[key] ?? key;
    if (values) {
      for (const name in values) {
        text = text.split(`{${name}}`).join(String(values[name]));
      }
    }
    return text;
  }

  let {
    open = false,
    existingIds = [],
    themeOptions = ['ultimate', 'amoled', 'windows-dark', 'midnight', 'minimal', 'cyberpunk', 'rgb-gaming', 'neon'],
    widgetNames = {},
    tr,
    oncreate,
    onclose,
  }: {
    open?: boolean;
    existingIds?: Iterable<string>;
    themeOptions?: string[];
    widgetNames?: Record<string, string>;
    tr?: TranslateFn;
    oncreate: (page: PageDef) => void;
    onclose: () => void;
  } = $props();

  const tFn = $derived(tr ?? defaultTr);

  const WIDGET_LABELS: Record<string, string> = {
    clock: 'Clock',
    media: 'Media',
    metrics: 'Metrics',
    notifications: 'Notifications',
    controls: 'Quick Controls',
    visualizer: 'Visualizer',
    weather: 'Weather',
    battery: 'Battery',
    deck: 'Deck',
    system: 'System',
    processes: 'Processes',
    ai: 'AI Sessions',
    models: 'Models',
    calendar: 'Calendar',
    discord: 'Discord',
    timer: 'Timer',
    todo: 'Tasks',
  };

  const WIDGET_COLORS: Record<string, string> = {
    clock: '#38bdf8',
    media: '#a855f7',
    metrics: '#2dd4bf',
    notifications: '#fb7185',
    controls: '#60cdff',
    visualizer: '#c084fc',
    weather: '#fbbf24',
    battery: '#4ade80',
    deck: '#818cf8',
    system: '#22d3ee',
    processes: '#f59e0b',
    ai: '#a78bfa',
    models: '#34d399',
    calendar: '#60a5fa',
    discord: '#818cf8',
  };

  const templates = $derived(tr ? getTemplates(tr) : getTemplates());
  const keyGrids = $derived(tr ? getKeyGrids(tr) : getKeyGrids());
  const allTemplates = $derived([...templates, ...keyGrids]);

  let activeTab = $state<PlannerTab>('all');
  let selectedId = $state<string>('phonebox-overview');
  let customName = $state('PhoneBox Dashboard');
  let nameDirty = $state(false);
  let category = $state('');
  let grid = $state<GridName>('12x6');
  let themeOverride = $state('');
  let disabledWidgets = $state<number[]>([]);

  const selectedTemplate = $derived<Template | null>(
    selectedId === 'blank' ? null : (allTemplates.find((tpl) => tpl.id === selectedId) ?? allTemplates[0] ?? null),
  );

  const visibleTemplates = $derived.by(() => {
    if (activeTab === 'blank') return [];
    if (activeTab === 'all') return allTemplates;
    if (activeTab === 'dashboards') return allTemplates.filter((tpl) => tpl.category === 'dashboards');
    if (activeTab === 'media-controls') return allTemplates.filter((tpl) => tpl.category === 'media' || tpl.category === 'controls');
    if (activeTab === 'work-dev') return allTemplates.filter((tpl) => tpl.category === 'work' || tpl.category === 'gaming');
    return allTemplates.filter((tpl) => tpl.category === 'grids');
  });

  // Reset planner state cleanly whenever modal opens.
  $effect(() => {
    if (open) {
      activeTab = 'all';
      const initial = allTemplates.find((tpl) => tpl.id === 'phonebox-overview') ?? allTemplates[0] ?? null;
      selectTemplate(initial, false);
    }
  });

  function selectTemplate(tpl: Template | null, markTab = true) {
    if (tpl) {
      selectedId = tpl.id;
      customName = tpl.name.split(' · ').pop()!.trim();
      grid = tpl.recommendedGrid ?? '12x6';
      category = tpl.category === 'dashboards' ? 'Dashboards' : tpl.category === 'media' ? 'Media' : tpl.category === 'controls' ? 'Controls' : '';
    } else {
      selectedId = 'blank';
      customName = tFn('Nová stránka');
      grid = '12x6';
      category = '';
      if (markTab) activeTab = 'blank';
    }
    nameDirty = false;
    themeOverride = '';
    disabledWidgets = [];
  }

  function switchTab(tab: PlannerTab) {
    activeTab = tab;
    if (tab === 'blank') {
      selectTemplate(null, false);
      return;
    }
    const list =
      tab === 'all'
        ? allTemplates
        : tab === 'dashboards'
          ? allTemplates.filter((tpl) => tpl.category === 'dashboards')
          : tab === 'media-controls'
            ? allTemplates.filter((tpl) => tpl.category === 'media' || tpl.category === 'controls')
            : tab === 'work-dev'
              ? allTemplates.filter((tpl) => tpl.category === 'work' || tpl.category === 'gaming')
              : allTemplates.filter((tpl) => tpl.category === 'grids');
    if (list.length > 0 && !list.some((tpl) => tpl.id === selectedId)) {
      selectTemplate(list[0], false);
    }
  }

  function toggleWidget(idx: number) {
    if (disabledWidgets.includes(idx)) {
      disabledWidgets = disabledWidgets.filter((i) => i !== idx);
    } else {
      disabledWidgets = [...disabledWidgets, idx];
    }
  }

  const includedIndices = $derived.by(() => {
    if (!selectedTemplate) return [] as number[];
    return selectedTemplate.widgets.map((_, idx) => idx).filter((idx) => !disabledWidgets.includes(idx));
  });

  const previewWidgets = $derived.by((): Omit<WidgetDef, 'id'>[] => {
    if (!selectedTemplate) return [];
    const picked = selectedTemplate.widgets
      .filter((_, idx) => !disabledWidgets.includes(idx))
      .map((w) => JSON.parse(JSON.stringify(w)) as Omit<WidgetDef, 'id'>);
    if (grid !== '12x6' && picked.length > 0) {
      rescale(picked, gridOf('12x6'), gridOf(grid));
    }
    return picked;
  });

  const previewGrid = $derived(gridOf(grid));
  const validation = $derived(validatePageLayout(previewWidgets, grid));

  function labelForWidget(type: string): string {
    return widgetNames[type] ?? WIDGET_LABELS[type] ?? type;
  }

  function accentForWidget(type: string): string {
    return WIDGET_COLORS[type] ?? '#38bdf8';
  }

  function miniKeys(w: Omit<WidgetDef, 'id'>): DeckButton[] {
    return (w.config?.buttons ?? []) as DeckButton[];
  }

  function miniColor(w: Omit<WidgetDef, 'id'>, b: DeckButton, n: number): string {
    const pack = packs[w.config?.pack as string];
    if (!b.color && pack) return splitSwatch(swatchAt(pack, n, (w.config?.cols as number) ?? 3)).background;
    return palette[b.color ?? ''] ?? b.color ?? '#636366';
  }

  function handleCreate() {
    const page = instantiateTemplatePage(
      selectedTemplate,
      {
        name: nameDirty ? customName : customName || undefined,
        category: category.trim() || undefined,
        grid,
        theme: themeOverride || undefined,
        includedWidgetIndices: selectedTemplate ? includedIndices : undefined,
      },
      existingIds,
    );
    oncreate(page);
  }

  function onKeyDown(e: KeyboardEvent) {
    if (e.key === 'Escape') onclose();
  }
</script>

{#if open}
  <!-- svelte-ignore a11y_no_static_element_interactions -->
  <div class="planner-backdrop" role="presentation" onclick={onclose}>
    <div
      class="planner-modal"
      role="dialog"
      aria-modal="true"
      aria-label={tFn('Plánovač stránky')}
      tabindex="-1"
      onclick={(e) => e.stopPropagation()}
      onkeydown={onKeyDown}
    >
      <header class="planner-head">
        <div class="head-title">
          <span class="head-icon"><Sparkles size="2.4vmin" /></span>
          <div>
            <h2>{tFn('Plánovač stránky')}</h2>
            <p>{tFn('Vyber šablonu nebo prázdnou stránku, uprav mřížku a vytvoř rozložení.')}</p>
          </div>
        </div>
        <button class="close-btn" aria-label={tFn('Zrušit')} onclick={onclose}>
          <X size="2.6vmin" />
        </button>
      </header>

      <nav class="tab-bar" aria-label="Template categories">
        <button class:active={activeTab === 'all'} onclick={() => switchTab('all')}>{tFn('Vše')}</button>
        <button class:active={activeTab === 'dashboards'} onclick={() => switchTab('dashboards')}>{tFn('Přehledy')}</button>
        <button class:active={activeTab === 'media-controls'} onclick={() => switchTab('media-controls')}>{tFn('Média a ovládání')}</button>
        <button class:active={activeTab === 'work-dev'} onclick={() => switchTab('work-dev')}>{tFn('Práce a vývoj')}</button>
        <button class:active={activeTab === 'grids'} onclick={() => switchTab('grids')}>{tFn('Mřížky tlačítek')}</button>
        <button class:active={activeTab === 'blank'} onclick={() => switchTab('blank')}>{tFn('Prázdná')}</button>
      </nav>

      <div class="planner-body">
        <section class="gallery-pane">
          <div class="template-grid">
            {#if activeTab === 'all' || activeTab === 'blank'}
              <button
                class="tpl-card"
                class:selected={selectedId === 'blank'}
                onclick={() => selectTemplate(null, false)}
              >
                <div class="mini-wrap empty">
                  <div class="mini-inner empty-inner">
                    <Plus size="2.8vmin" />
                  </div>
                </div>
                <strong>{tFn('Prázdná stránka')}</strong>
                <small>{tFn('Poskládej si ji od začátku.')}</small>
              </button>
            {/if}

            {#each visibleTemplates as tpl (tpl.id)}
              <button
                class="tpl-card"
                class:selected={selectedId === tpl.id}
                onclick={() => selectTemplate(tpl, false)}
              >
                <div class="mini-wrap">
                  <div class="mini-inner">
                    {#each tpl.widgets as w, idx (idx)}
                      <div
                        class="mini-w"
                        style="left:{(w.x / 12) * 100}%;top:{(w.y / 6) * 100}%;width:{(w.w / 12) * 100}%;height:{(w.h / 6) * 100}%"
                      >
                        {#if w.type === 'deck'}
                          <div class="mini-deck" style="grid-template-columns:repeat({w.config?.cols ?? 3},minmax(0,1fr))">
                            {#each miniKeys(w).slice(0, 24) as b, n (n)}
                              <span class="mini-key" style="background:{miniColor(w, b, n)}"></span>
                            {/each}
                          </div>
                        {:else if w.type === 'metrics' && w.config?.layout === 'row'}
                          <div class="mini-metrics-row">
                            <span style="border-color:#2dd4bf"></span>
                            <span style="border-color:#84cc16"></span>
                            <span style="border-color:#818cf8"></span>
                            <span style="border-color:#f59e0b"></span>
                          </div>
                        {:else}
                          <div
                            class="mini-box"
                            style="border-color:{accentForWidget(w.type)};background:rgba(255,255,255,0.06)"
                          >
                            <span>{labelForWidget(w.type)}</span>
                          </div>
                        {/if}
                      </div>
                    {/each}
                  </div>
                </div>
                <strong>{tpl.name}</strong>
                <small>{tpl.about}</small>
              </button>
            {/each}
          </div>
        </section>

        <aside class="inspector-pane">
          <div class="blueprint-head">
            <span class="bp-title"><LayoutGrid size="2vmin" /> {tFn('Živý náhled rozložení')}</span>
            <span class="bp-badge" class:valid={validation.valid} class:invalid={!validation.valid}>
              {validation.valid ? tFn('Rozvržení v pořádku') : tFn('Překrytí nebo mimo mřížku')}
            </span>
          </div>

          <div class="blueprint-stage">
            <div class="blueprint-inner">
              {#if previewWidgets.length === 0}
                <div class="bp-empty">
                  {tFn('Prázdné plátno', { cols: previewGrid.cols, rows: previewGrid.rows })}
                </div>
              {:else}
                {#each previewWidgets as w, idx (idx)}
                  <div
                    class="bp-widget"
                    class:clash={validation.collidingIndices.includes(idx)}
                    style="left:{(w.x / previewGrid.cols) * 100}%;top:{(w.y / previewGrid.rows) * 100}%;width:{(w.w / previewGrid.cols) * 100}%;height:{(w.h / previewGrid.rows) * 100}%"
                  >
                    <div class="bp-card" style="border-color:{validation.collidingIndices.includes(idx) ? '#ef4444' : accentForWidget(w.type)}">
                      <strong>{labelForWidget(w.type)}</strong>
                      <small>{w.w} × {w.h}</small>
                    </div>
                  </div>
                {/each}
              {/if}
            </div>
          </div>

          <div class="form-fields">
            <label class="field-row">
              <span>{tFn('Název stránky')}</span>
              <input
                type="text"
                value={customName}
                oninput={(e) => {
                  customName = (e.currentTarget as HTMLInputElement).value;
                  nameDirty = true;
                }}
              />
            </label>

            <label class="field-row">
              <span>{tFn('Kategorie / složka')}</span>
              <input
                type="text"
                placeholder={tFn('např. Přehledy, Média')}
                bind:value={category}
              />
            </label>

            <label class="field-row">
              <span>{tFn('Mřížka stránky')}</span>
              <select bind:value={grid}>
                <option value="12x6">12 × 6</option>
                <option value="18x9">18 × 9</option>
                <option value="24x12">24 × 12</option>
              </select>
            </label>

            <label class="field-row">
              <span>{tFn('Vzhled stránky')}</span>
              <select bind:value={themeOverride}>
                <option value="">{tFn('Jako ostatní')}</option>
                {#each themeOptions as th (th)}
                  <option value={th}>{th}</option>
                {/each}
              </select>
            </label>
          </div>

          {#if selectedTemplate && selectedTemplate.widgets.length > 0}
            <div class="widget-toggles">
              <div class="wt-label">{tFn('Widgety na stránce')}</div>
              <div class="wt-list">
                {#each selectedTemplate.widgets as w, idx (idx)}
                  <label class="wt-chip" class:checked={!disabledWidgets.includes(idx)}>
                    <input
                      type="checkbox"
                      checked={!disabledWidgets.includes(idx)}
                      onchange={() => toggleWidget(idx)}
                    />
                    <span>{labelForWidget(w.type)} ({w.w}×{w.h})</span>
                  </label>
                {/each}
              </div>
            </div>
          {/if}

          <div class="planner-actions">
            <button class="btn-cancel" onclick={onclose}>{tFn('Zrušit')}</button>
            <button class="btn-create" disabled={!validation.valid} onclick={handleCreate}>
              <Check size="2.2vmin" /> {tFn('Vytvořit stránku')}
            </button>
          </div>
        </aside>
      </div>
    </div>
  </div>
{/if}

<style>
  .planner-backdrop {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
    z-index: 60;
    background: rgba(3, 5, 10, 0.8);
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 2%;
  }

  .planner-modal {
    width: 96%;
    max-width: 1020px;
    height: 92%;
    max-height: 700px;
    background: #0d1018;
    border: 1px solid rgba(56, 189, 248, 0.32);
    border-radius: 16px;
    color: #f4f4f6;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    box-shadow: 0 24px 60px rgba(0, 0, 0, 0.72);
  }

  .planner-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 12px 16px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    background: rgba(255, 255, 255, 0.02);
    flex-shrink: 0;
  }

  .head-title {
    display: flex;
    align-items: center;
    min-width: 0;
  }

  .head-icon {
    width: 34px;
    height: 34px;
    border-radius: 10px;
    background: rgba(56, 189, 248, 0.16);
    color: #38bdf8;
    display: flex;
    align-items: center;
    justify-content: center;
    margin-right: 10px;
    flex-shrink: 0;
  }

  .head-title h2 {
    margin: 0;
    font-size: 16px;
    font-weight: 700;
    line-height: 1.2;
  }

  .head-title p {
    margin: 2px 0 0;
    font-size: 12px;
    color: #9ca3af;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .close-btn {
    width: 34px;
    height: 34px;
    border-radius: 50%;
    background: rgba(255, 255, 255, 0.08);
    color: #f4f4f6;
    border: 0;
    display: flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    flex-shrink: 0;
  }

  .tab-bar {
    display: flex;
    flex-wrap: wrap;
    padding: 8px 16px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
    background: rgba(255, 255, 255, 0.015);
    flex-shrink: 0;
  }

  .tab-bar button {
    padding: 6px 12px;
    margin: 2px 6px 2px 0;
    border-radius: 99px;
    border: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.05);
    color: #cbd5e1;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }

  .tab-bar button.active {
    background: #38bdf8;
    border-color: #38bdf8;
    color: #06101b;
  }

  .planner-body {
    flex: 1;
    min-height: 0;
    display: flex;
    flex-direction: row;
  }

  .gallery-pane {
    flex: 1.35;
    min-width: 0;
    overflow-y: auto;
    padding: 14px 16px;
    border-right: 1px solid rgba(255, 255, 255, 0.08);
  }

  .template-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(170px, 1fr));
    grid-gap: 10px;
  }

  .tpl-card {
    display: flex;
    flex-direction: column;
    text-align: left;
    padding: 10px;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.04);
    border: 1px solid rgba(255, 255, 255, 0.09);
    color: inherit;
    cursor: pointer;
  }

  .tpl-card:hover {
    border-color: rgba(56, 189, 248, 0.55);
    background: rgba(56, 189, 248, 0.08);
  }

  .tpl-card.selected {
    border-color: #38bdf8;
    background: rgba(56, 189, 248, 0.14);
    box-shadow: 0 0 0 1px #38bdf8;
  }

  .tpl-card strong {
    margin-top: 8px;
    font-size: 13px;
    line-height: 1.25;
  }

  .tpl-card small {
    margin-top: 3px;
    font-size: 11px;
    color: #9ca3af;
    line-height: 1.35;
  }

  /* 2:1 proportional thumbnail without aspect-ratio (Chrome 75 / Safari 13 safe) */
  .mini-wrap {
    position: relative;
    width: 100%;
    padding-top: 50%;
    border-radius: 7px;
    background: #05070c;
    overflow: hidden;
  }

  .mini-wrap.empty {
    border: 1px dashed rgba(255, 255, 255, 0.22);
    background: transparent;
  }

  .mini-inner {
    position: absolute;
    top: 0;
    right: 0;
    bottom: 0;
    left: 0;
  }

  .empty-inner {
    display: flex;
    align-items: center;
    justify-content: center;
    color: #9ca3af;
  }

  .mini-w {
    position: absolute;
    padding: 2px;
    box-sizing: border-box;
  }

  .mini-box {
    width: 100%;
    height: 100%;
    border-radius: 4px;
    border: 1px solid #38bdf8;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 2px;
    overflow: hidden;
  }

  .mini-box span {
    font-size: 8.5px;
    font-weight: 700;
    color: #e2e8f0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .mini-metrics-row {
    width: 100%;
    height: 100%;
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    grid-gap: 2px;
  }

  .mini-metrics-row span {
    border-radius: 3px;
    border: 1px solid #2dd4bf;
    background: rgba(255, 255, 255, 0.05);
  }

  .mini-deck {
    width: 100%;
    height: 100%;
    display: grid;
    grid-gap: 2px;
    padding: 2px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.05);
  }

  .mini-key {
    border-radius: 2px;
    opacity: 0.9;
  }

  .inspector-pane {
    flex: 1;
    min-width: 260px;
    overflow-y: auto;
    padding: 14px 16px;
    display: flex;
    flex-direction: column;
    background: rgba(255, 255, 255, 0.02);
  }

  .blueprint-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
  }

  .bp-title {
    display: inline-flex;
    align-items: center;
    font-size: 12px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: #94a3b8;
  }

  .bp-title :global(svg) {
    margin-right: 6px;
    color: #38bdf8;
  }

  .bp-badge {
    font-size: 11px;
    font-weight: 700;
    padding: 2px 8px;
    border-radius: 99px;
  }

  .bp-badge.valid {
    background: rgba(34, 197, 94, 0.16);
    color: #4ade80;
  }

  .bp-badge.invalid {
    background: rgba(239, 68, 68, 0.2);
    color: #f87171;
  }

  .blueprint-stage {
    position: relative;
    width: 100%;
    padding-top: 50%;
    border-radius: 10px;
    background: #04060b;
    border: 1px solid rgba(255, 255, 255, 0.12);
    margin-bottom: 12px;
    flex-shrink: 0;
  }

  .blueprint-inner {
    position: absolute;
    top: 4px;
    right: 4px;
    bottom: 4px;
    left: 4px;
  }

  .bp-empty {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #64748b;
    font-size: 12px;
    border: 1px dashed rgba(255, 255, 255, 0.15);
    border-radius: 6px;
  }

  .bp-widget {
    position: absolute;
    padding: 2px;
    box-sizing: border-box;
  }

  .bp-card {
    width: 100%;
    height: 100%;
    border-radius: 6px;
    border: 1.5px solid #38bdf8;
    background: rgba(56, 189, 248, 0.1);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 2px 4px;
    overflow: hidden;
    text-align: center;
  }

  .bp-widget.clash .bp-card {
    background: rgba(239, 68, 68, 0.24);
  }

  .bp-card strong {
    font-size: 10.5px;
    line-height: 1.15;
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .bp-card small {
    font-size: 9.5px;
    color: #94a3b8;
  }

  .form-fields {
    display: flex;
    flex-direction: column;
  }

  .field-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 8px;
    font-size: 12.5px;
  }

  .field-row span {
    width: 120px;
    flex-shrink: 0;
    color: #cbd5e1;
    padding-right: 8px;
  }

  .field-row input,
  .field-row select {
    flex: 1;
    min-width: 0;
    padding: 6px 10px;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.16);
    background: rgba(255, 255, 255, 0.08);
    color: #fff;
    font-size: 12.5px;
  }

  .field-row select option {
    background: #121622;
    color: #fff;
  }

  .widget-toggles {
    margin-top: 4px;
    margin-bottom: 12px;
  }

  .wt-label {
    font-size: 11px;
    font-weight: 700;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: #94a3b8;
    margin-bottom: 6px;
  }

  .wt-list {
    display: flex;
    flex-wrap: wrap;
  }

  .wt-chip {
    display: inline-flex;
    align-items: center;
    padding: 4px 8px;
    margin: 0 6px 6px 0;
    border-radius: 8px;
    border: 1px solid rgba(255, 255, 255, 0.12);
    background: rgba(255, 255, 255, 0.04);
    font-size: 11.5px;
    cursor: pointer;
  }

  .wt-chip.checked {
    border-color: rgba(56, 189, 248, 0.5);
    background: rgba(56, 189, 248, 0.12);
  }

  .wt-chip input {
    margin: 0 6px 0 0;
  }

  .planner-actions {
    margin-top: auto;
    padding-top: 10px;
    display: flex;
    justify-content: flex-end;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
  }

  .btn-cancel,
  .btn-create {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 8px 14px;
    border-radius: 9px;
    border: 0;
    font-size: 13px;
    font-weight: 700;
    cursor: pointer;
  }

  .btn-cancel {
    background: rgba(255, 255, 255, 0.1);
    color: #e2e8f0;
    margin-right: 8px;
  }

  .btn-create {
    background: #38bdf8;
    color: #06101b;
  }

  .btn-create :global(svg) {
    margin-right: 6px;
  }

  .btn-create:disabled {
    opacity: 0.45;
    cursor: default;
  }

  /* Compact / landscape-phone screens */
  @media (max-width: 760px) {
    .planner-modal {
      width: 98%;
      height: 95%;
      max-height: none;
      border-radius: 12px;
    }

    .planner-body {
      flex-direction: column;
      overflow-y: auto;
    }

    .gallery-pane {
      flex: none;
      overflow-y: visible;
      border-right: 0;
      border-bottom: 1px solid rgba(255, 255, 255, 0.08);
    }

    .inspector-pane {
      flex: none;
      min-width: 0;
      overflow-y: visible;
    }

    .template-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
  }
</style>
