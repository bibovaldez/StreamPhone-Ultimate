<script lang="ts">
  import { Loader2 } from '@lucide/svelte';
  import { buzz, conn } from '../conn.svelte';
  import Glyph from '../Glyph.svelte';
  import Ornament from '../Ornament.svelte';
  import { gapScale, packs, splitSwatch, swatchAt, type Frame, type Gap, type Shape, type Skin } from '../deckstyle';
  import { assetUrl, color, withOpacity } from '../theme';
  import type { DeckButton, KeyLook, WidgetDef } from '../types';

  let { def, grid = { cols: 12, rows: 6 } }: { def: WidgetDef; grid?: { cols: number; rows: number } } = $props();

  const c = $derived(def.config ?? {});
  const buttons = $derived((c.buttons ?? []) as DeckButton[]);
  const cols = $derived(Math.max(1, Math.min(12, (c.cols as number) ?? 6)));
  // Fixed rows keep the keys the same size however many there are.
  const rows = $derived(Math.max(1, Math.ceil(buttons.length / cols), (c.rows as number) ?? 0));
  const labels = $derived(c.labels !== false);
  const pack = $derived(packs[c.pack as string]);
  const gap = $derived(gapScale[(c.gap as Gap) ?? 'normal'] ?? 1);
  const square = $derived(c.square === true);
  const stroke = $derived((c.stroke as number) ?? pack?.stroke ?? 2.1);

  // Unless set, the picture grows with the key: roughly 38 % of its height.
  const iconSize = $derived.by(() => {
    const set = c.iconSize as number | undefined;
    if (set) return set;
    const keyHeight = ((def.h / grid.rows) * 93 - (rows - 1) * 2 * gap) / rows;
    const scale = ((c.iconScale as number) ?? 100) / 100;
    return Math.round(Math.min(15, Math.max(3.2, keyHeight * 0.38 * scale)) * 10) / 10;
  });

  const lookOf = (b: DeckButton): KeyLook => b.look ?? (c.look as KeyLook) ?? pack?.look ?? 'icon';
  const skinOf = (b: DeckButton): Skin => b.skin ?? (c.skin as Skin) ?? pack?.skin ?? 'none';
  const frameOf = (b: DeckButton): Frame => b.frame ?? (c.frame as Frame) ?? pack?.frame ?? 'none';
  const shapeOf = (): Shape => (c.shape as Shape) ?? pack?.shape ?? 'rounded';

  function style(b: DeckButton, i: number) {
    const look = lookOf(b);
    const fromPack = pack ? splitSwatch(swatchAt(pack, i, cols)) : undefined;
    // `packColors`: the pack's palette wins over the keys' own colours, so a
    // deck that was coloured key by key can still be dressed in one go.
    const forced = c.packColors === true && !!fromPack;
    const tint = forced ? fromPack!.background : (color(b.color) ?? fromPack?.background);
    const ink = color(b.ink) ?? (b.color && !forced ? undefined : fromPack?.ink);
    const vars: string[] = [];
    // A coloured tile needs some colour; a bare glyph follows the text colour.
    if (tint) vars.push(`--tint:${tint}`);
    else if (look !== 'glyph') vars.push('--tint:#636366');
    if (ink) vars.push(`--ink:${ink}`);
    if (look === 'tinted') vars.push(`--wash:${withOpacity(tint ?? '#8e8e93', 0.2)}`);
    const bg = color(b.background) ?? pack?.key;
    if (bg) vars.push(`--key:${bg}`);
    const label = color(b.labelColor) ?? ink;
    if (label) vars.push(`--label:${label}`);
    const ornament = color(c.ornament as string) ?? pack?.ornament;
    if (ornament) vars.push(`--ornament:${ornament}`);
    vars.push(`--icon:${iconSize}vmin`);
    return vars.join(';');
  }

  // Square keys: as big as the smaller side of their cell allows. CSS alone
  // cannot keep a grid cell's content square in both directions.
  let el = $state<HTMLDivElement>();
  let boxW = $state(0);
  let boxH = $state(0);
  const side = $derived.by(() => {
    if (!square || !el || !boxW || !boxH) return 0;
    const css = getComputedStyle(el);
    const gx = parseFloat(css.columnGap) || 0;
    const gy = parseFloat(css.rowGap) || 0;
    // A little air so rings and glows around the key stay inside its cell.
    return Math.max(0, Math.floor(Math.min((boxW - (cols - 1) * gx) / cols, (boxH - (rows - 1) * gy) / rows) * 0.92));
  });

  let failed = $state<number | null>(null);
  let loadingKeys = $state<number[]>([]);
  let folderLoadingIdx = $state<number | null>(null);
  let pendingConfirm = $state<{ idx: number; button: DeckButton } | null>(null);
  let openFolder = $state<DeckButton | null>(null);

  const isKeyLoading = (i: number) => loadingKeys.includes(i);

  function needsConfirm(b: DeckButton): boolean {
    return b.confirm === true || b.action?.do === 'system.shutdown' || b.action?.do === 'system.restart';
  }

  async function executeButton(i: number) {
    if (isKeyLoading(i)) return;
    buzz();
    loadingKeys = [...loadingKeys, i];
    const minSpin = new Promise((r) => setTimeout(r, 260));
    const [res] = await Promise.all([conn.press(def.id, i), minSpin]);
    loadingKeys = loadingKeys.filter((idx) => idx !== i);
    if (!res.ok) {
      failed = i;
      buzz(60);
      setTimeout(() => failed === i && (failed = null), 900);
    }
  }

  async function executeFolderButton(fi: number, fb: DeckButton) {
    if (folderLoadingIdx !== null) return;
    buzz();
    folderLoadingIdx = fi;
    const minSpin = new Promise((r) => setTimeout(r, 240));
    await Promise.all([conn.action(fb.action), minSpin]);
    folderLoadingIdx = null;
    openFolder = null;
  }

  async function press(i: number) {
    const b = buttons[i];
    if (!b) return;
    if (b.folder && b.folder.length > 0) {
      buzz();
      openFolder = b;
      return;
    }
    if (needsConfirm(b)) {
      buzz();
      pendingConfirm = { idx: i, button: b };
      return;
    }
    await executeButton(i);
  }

  async function confirmRun() {
    if (!pendingConfirm) return;
    const idx = pendingConfirm.idx;
    pendingConfirm = null;
    await executeButton(idx);
  }
</script>

<div
  class="deck shape-{shapeOf()}"
  class:square
  bind:this={el}
  bind:clientWidth={boxW}
  bind:clientHeight={boxH}
  style="grid-template-columns:repeat({cols},minmax(0,1fr));grid-template-rows:repeat({rows},minmax(0,1fr));--deck-gap:calc(var(--gap) * {gap})"
>
  {#each buttons as b, i (i)}
    {@const loading = isKeyLoading(i)}
    <button
      class="key {lookOf(b)} frame-{frameOf(b)}"
      class:failed={failed === i}
      class:loading
      style="{style(b, i)}{side ? `;width:${side}px;height:${side}px` : ''}"
      aria-label={b.label || b.text}
      aria-busy={loading}
      onclick={() => press(i)}
    >
      <Ornament kind={skinOf(b)} />
      {#if b.dot}
        <span class="dot" style="color:{color(b.dot)}"></span>
      {/if}
      {#if b.caption}
        <span class="caption">{b.caption}</span>
      {/if}
      {#if loading}
        <span class="tile loading-tile"><Loader2 class="spin" strokeWidth={2.4} /></span>
      {:else if b.text}
        <span class="text" class:long={b.text.length > 3}>{b.text}</span>
      {:else if b.image}
        <img class="tile pic" src={assetUrl(b.image)} alt="" draggable="false" />
      {:else}
        <span class="tile"><Glyph name={b.icon} {stroke} /></span>
      {/if}
      {#if labels && b.label}
        <span class="name">{b.label}</span>
      {/if}
    </button>
  {/each}
</div>

{#if pendingConfirm}
  <div class="confirm-overlay" role="presentation" onclick={() => (pendingConfirm = null)}>
    <div class="confirm-box" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && (pendingConfirm = null)}>
      <div class="confirm-title">Confirm Action</div>
      <div class="confirm-text">Run "{pendingConfirm.button.label || pendingConfirm.button.text || pendingConfirm.button.action.do}" on Windows?</div>
      <div class="confirm-actions">
        <button class="c-cancel" onclick={() => (pendingConfirm = null)}>Cancel</button>
        <button class="c-ok" onclick={confirmRun}>Confirm</button>
      </div>
    </div>
  </div>
{/if}

{#if openFolder}
  <div class="confirm-overlay" role="presentation" onclick={() => (openFolder = null)}>
    <div class="folder-box" role="dialog" aria-modal="true" tabindex="-1" onclick={(e) => e.stopPropagation()} onkeydown={(e) => e.key === 'Escape' && (openFolder = null)}>
      <div class="confirm-title">{openFolder.label}</div>
      <div class="folder-grid">
        {#each openFolder.folder ?? [] as fb, fi (fi)}
          <button
            class="folder-item"
            disabled={folderLoadingIdx !== null}
            onclick={() => executeFolderButton(fi, fb)}
          >
            {#if folderLoadingIdx === fi}
              <Loader2 size="4vmin" class="spin" />
            {:else}
              <Glyph name={fb.icon} {stroke} />
            {/if}
            <span>{fb.label}</span>
          </button>
        {/each}
      </div>
      <button class="c-cancel" style="width:100%;margin-top:2vmin" onclick={() => (openFolder = null)}>Close</button>
    </div>
  </div>
{/if}

<style>
  .deck {
    display: grid;
    grid-gap: var(--deck-gap, var(--gap));
    min-width: 0;
    min-height: 0;
  }
  /* Square keys: each one as tall as it is wide, centred in its cell. */
  .square .key {
    justify-self: center;
    align-self: center;
    margin: 0;
  }
  .key {
    --tint: var(--text);
    --face: var(--key, var(--card));
    --edge: var(--line);
    position: relative;
    background: var(--key-edges, none), var(--key-sheen, var(--sheen)), var(--face);
    border: var(--line-w, 1px) solid var(--line);
    border-radius: var(--radius);
    box-shadow: var(--shadow);
    -webkit-backdrop-filter: var(--card-blur);
    backdrop-filter: var(--card-blur);
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    padding: 1vmin;
    transition: transform 0.4s var(--spring), filter 0.2s;
  }
  .key > :global(:not(.orn)) {
    position: relative;
    z-index: 1;
  }
  .key:active {
    transform: scale(0.93);
    filter: brightness(1.3);
    transition: transform 0.07s, filter 0.07s;
  }
  .key.failed {
    border-color: var(--bad);
    animation: shake 0.3s;
  }
  .key.loading {
    filter: brightness(1.12);
  }
  .loading-tile :global(svg),
  .folder-item :global(.spin) {
    width: 62%;
    height: 62%;
    animation: spin 0.72s linear infinite;
  }
  .folder-item :global(.spin) {
    width: 4vmin;
    height: 4vmin;
  }
  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }

  /* Shapes. */
  .shape-squircle .key {
    border-radius: 24%;
  }
  .shape-circle .key {
    border-radius: 50%;
  }
  .shape-square .key {
    border-radius: 0.6vmin;
  }
  .shape-pill .key {
    border-radius: 999px;
  }
  /* Two corners cut off. Clipping also cuts the border there, so the slanted
     edges are painted back as thin lines in the background. */
  .shape-cut .key {
    --c: 2.2vmin;
    --stop: calc(var(--c) * 0.7071 + 0.3vmin);
    border-radius: 0;
    -webkit-clip-path: polygon(var(--c) 0, 100% 0, 100% calc(100% - var(--c)), calc(100% - var(--c)) 100%, 0 100%, 0 var(--c));
    clip-path: polygon(var(--c) 0, 100% 0, 100% calc(100% - var(--c)), calc(100% - var(--c)) 100%, 0 100%, 0 var(--c));
    --key-edges: linear-gradient(135deg, var(--edge) var(--stop), transparent var(--stop)), linear-gradient(315deg, var(--edge) var(--stop), transparent var(--stop));
  }

  /* Frames. */
  .frame-bevel {
    border: 0.55vmin solid rgba(255, 255, 255, 0.85);
    box-shadow:
      inset 0 0 0 0.25vmin rgba(255, 255, 255, 0.35),
      inset 0 -0.9vmin 1.4vmin rgba(0, 0, 0, 0.16),
      0 0.9vmin 1.8vmin rgba(0, 0, 0, 0.3);
  }
  .frame-outline {
    --edge: var(--tint);
    border: 0.35vmin solid var(--tint);
    box-shadow: none;
  }
  /* A comic panel: a thick ink line and a hard shadow. */
  .frame-ink {
    --edge: #111;
    border: 0.55vmin solid #111;
    box-shadow: 0.7vmin 0.7vmin 0 #111;
  }
  .frame-ink.key {
    margin: 0 0.7vmin 0.7vmin 0;
  }
  /* Brackets in the corners, the key itself stays bare. */
  .frame-brackets {
    --b: var(--tint);
    --bl: 26%;
    --bt: 0.4vmin;
    border-color: transparent;
    box-shadow: none;
    --key-edges:
      linear-gradient(var(--b), var(--b)) left top / var(--bl) var(--bt) no-repeat, linear-gradient(var(--b), var(--b)) left top / var(--bt) var(--bl) no-repeat,
      linear-gradient(var(--b), var(--b)) right top / var(--bl) var(--bt) no-repeat, linear-gradient(var(--b), var(--b)) right top / var(--bt) var(--bl) no-repeat,
      linear-gradient(var(--b), var(--b)) left bottom / var(--bl) var(--bt) no-repeat, linear-gradient(var(--b), var(--b)) left bottom / var(--bt) var(--bl) no-repeat,
      linear-gradient(var(--b), var(--b)) right bottom / var(--bl) var(--bt) no-repeat, linear-gradient(var(--b), var(--b)) right bottom / var(--bt) var(--bl) no-repeat;
  }
  .frame-glow {
    --edge: var(--tint);
    border: 0.3vmin solid var(--tint);
    box-shadow:
      0 0 1.6vmin var(--tint),
      inset 0 0 1.2vmin var(--tint);
  }
  .frame-glow .tile,
  .frame-glow .text {
    filter: drop-shadow(0 0 1vmin var(--tint));
  }
  .frame-inset {
    border-color: rgba(0, 0, 0, 0.35);
    box-shadow:
      inset 0 0.8vmin 1.4vmin rgba(0, 0, 0, 0.35),
      inset 0 -0.3vmin 0 rgba(255, 255, 255, 0.18);
  }
  .frame-double {
    --edge: var(--tint);
    border: 0.3vmin solid var(--tint);
    box-shadow:
      0 0 0 0.6vmin var(--bg),
      0 0 0 0.95vmin var(--tint),
      0 0.9vmin 1.6vmin rgba(0, 0, 0, 0.4);
  }
  .frame-double.key {
    margin: 1vmin;
  }
  .frame-none {
    border-color: transparent;
  }

  /* The picture on a key: by default a coloured rounded tile with a white
     glyph, like an app icon. */
  .tile {
    width: calc(var(--icon, 9.4vmin) * var(--btn-scale, 1));
    height: calc(var(--icon, 9.4vmin) * var(--btn-scale, 1));
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 27%;
    color: var(--ink, #fff);
    background: linear-gradient(180deg, rgba(255, 255, 255, 0.3) 0%, rgba(255, 255, 255, 0) 70%), var(--tint);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.28), 0 0.8vmin 1.8vmin rgba(0, 0, 0, 0.35);
  }
  .pic {
    object-fit: cover;
    background: none;
    box-shadow: 0 0.8vmin 1.8vmin rgba(0, 0, 0, 0.35);
  }

  /* glyph: just the icon in its colour. */
  .glyph .tile:not(.pic) {
    background: none;
    box-shadow: none;
    color: var(--ink, var(--tint));
    /* Tube-screen themes make the symbols glow like their text. */
    filter: var(--glow-f, none);
  }
  .glyph .tile:not(.pic) :global(svg) {
    width: 86%;
    height: 86%;
  }

  /* tinted: the icon in its colour on a wash of the same colour. */
  .tinted {
    --face: var(--wash);
  }
  .tinted .tile:not(.pic) {
    background: none;
    box-shadow: none;
    color: var(--ink, var(--tint));
  }
  .tinted .tile:not(.pic) :global(svg) {
    width: 86%;
    height: 86%;
  }

  /* filled: the whole key is the colour. */
  .filled {
    --face: var(--tint);
    --key-sheen: linear-gradient(180deg, rgba(255, 255, 255, 0.26) 0%, rgba(255, 255, 255, 0) 70%);
    --label-default: rgba(255, 255, 255, 0.92);
  }
  /* Flat looks keep their colour flat. */
  .filled.frame-ink {
    --key-sheen: none;
  }
  .filled.frame-none,
  .filled:not([class*='frame-']) {
    border-color: rgba(255, 255, 255, 0.18);
  }
  .filled .tile:not(.pic) {
    background: none;
    box-shadow: none;
  }
  .filled .tile:not(.pic) :global(svg) {
    width: 86%;
    height: 86%;
  }
  .filled .text,
  .filled .caption {
    color: var(--ink, #fff);
  }

  /* Text keys: SCENE 1, BRB, LIVE… */
  .text {
    font-size: calc(var(--icon) * 0.92);
    font-weight: 800;
    line-height: 1;
    letter-spacing: -0.02em;
    color: var(--ink, var(--tint));
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
  }
  .text.long {
    font-size: calc(var(--icon) * 0.6);
    letter-spacing: 0;
  }
  .caption {
    font-size: 2.1vmin;
    font-weight: 700;
    letter-spacing: 0.16em;
    text-transform: uppercase;
    color: var(--accent);
    margin-bottom: 0.8vmin;
  }
  .dot {
    width: 1.5vmin;
    height: 1.5vmin;
    border-radius: 50%;
    margin-bottom: 1.2vmin;
    background: currentColor;
    box-shadow: 0 0 1.4vmin currentColor;
  }
  .name {
    margin-top: 1.5vmin;
    font-size: calc(2.65vmin * var(--font-scale, 1));
    font-weight: 600;
    letter-spacing: -0.005em;
    color: var(--label, var(--label-default, var(--dim)));
    max-width: 100%;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  @keyframes shake {
    25% {
      transform: translateX(-0.8vmin);
    }
    75% {
      transform: translateX(0.8vmin);
    }
  }
  .confirm-overlay {
    position: fixed;
    inset: 0;
    z-index: 50;
    background: rgba(0, 0, 0, 0.78);
    backdrop-filter: blur(10px);
    display: grid;
    place-items: center;
    padding: 3vmin;
  }
  .confirm-box,
  .folder-box {
    width: min(82vw, 520px);
    background: var(--card);
    border: 1px solid var(--line);
    border-radius: var(--radius);
    padding: 3.2vmin;
    color: var(--text);
    box-shadow: 0 2vmin 6vmin rgba(0, 0, 0, 0.65);
  }
  .confirm-title {
    font-size: 3.8vmin;
    font-weight: 750;
    margin-bottom: 1.2vmin;
  }
  .confirm-text {
    font-size: 2.8vmin;
    color: var(--dim);
    margin-bottom: 2.8vmin;
  }
  .confirm-actions {
    display: flex;
    gap: 1.6vmin;
  }
  .confirm-actions button,
  .c-cancel {
    flex: 1;
    padding: 1.8vmin;
    border-radius: 2vmin;
    font-size: 2.8vmin;
    font-weight: 700;
  }
  .c-cancel {
    background: var(--card-hi);
    color: var(--text);
  }
  .c-ok {
    background: var(--bad);
    color: #fff;
  }
  .folder-grid {
    display: grid;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    gap: 1.6vmin;
  }
  .folder-item {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1vmin;
    padding: 2vmin 1vmin;
    border-radius: 2vmin;
    background: var(--card-hi);
    border: 1px solid var(--line);
    font-size: 2.4vmin;
    font-weight: 600;
  }
</style>
