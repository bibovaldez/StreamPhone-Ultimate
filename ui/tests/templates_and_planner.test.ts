import assert from 'node:assert/strict';
import test from 'node:test';

import { BUILTIN_PROFILES, ensureProfiles, switchProfile } from '../src/lib/profiles.ts';
import {
  getKeyGrids,
  getTemplates,
  gridOf,
  instantiateTemplatePage,
  validatePageLayout,
} from '../src/lib/templates.ts';
import type { Config } from '../src/lib/types.ts';

const EXPECTED_LEGACY_IDS = [
  'premiere',
  'resolve',
  'aftereffects',
  'stream',
  'code',
  'meeting',
  'music',
  'game',
  'monitor',
];

const EXPECTED_PHONEBOX_IDS = [
  'phonebox-overview',
  'notifications-hub',
  'media-visualizer',
  'quick-controls',
];

test('all built-in templates and key grids have valid metadata and non-overlapping 12x6 layouts', () => {
  const templates = getTemplates();
  const keyGrids = getKeyGrids();

  const ids = new Set(templates.map((tpl) => tpl.id));
  for (const id of [...EXPECTED_PHONEBOX_IDS, ...EXPECTED_LEGACY_IDS]) {
    assert.ok(ids.has(id), `Expected template '${id}' to be present`);
  }
  assert.equal(keyGrids.length, 6, 'Expected 6 key grid presets');

  for (const tpl of [...templates, ...keyGrids]) {
    assert.ok(tpl.id.trim().length > 0, 'Template id must be non-empty');
    assert.ok(tpl.name.trim().length > 0, `Template '${tpl.id}' name must be non-empty`);
    assert.ok(tpl.about.trim().length > 0, `Template '${tpl.id}' about must be non-empty`);
    assert.ok(tpl.category.trim().length > 0, `Template '${tpl.id}' category must be non-empty`);
    assert.ok(tpl.widgets.length > 0, `Template '${tpl.id}' must contain at least one widget`);

    const check = validatePageLayout(tpl.widgets, '12x6');
    assert.equal(
      check.valid,
      true,
      `Template '${tpl.id}' failed 12x6 layout validation: ${JSON.stringify(check)}`,
    );
  }
});

test('PhoneBox-inspired templates expose expected widgets and options', () => {
  const templates = getTemplates();
  const byId = new Map(templates.map((tpl) => [tpl.id, tpl]));

  const overview = byId.get('phonebox-overview');
  assert.ok(overview);
  assert.equal(overview.category, 'dashboards');
  assert.equal(overview.widgets.length, 3);
  assert.deepEqual(
    overview.widgets.map((w) => [w.type, w.x, w.y, w.w, w.h]),
    [
      ['clock', 0, 0, 6, 4],
      ['media', 6, 0, 6, 4],
      ['metrics', 0, 4, 12, 2],
    ],
  );
  assert.equal(overview.widgets[0].config?.statusStrip, true);
  assert.equal(overview.widgets[0].config?.weather, true);
  assert.equal(overview.widgets[0].config?.frameless, true);
  assert.equal(overview.widgets[1].config?.variant, 'phonebox');
  assert.equal(overview.widgets[1].config?.showVisualizer, true);
  assert.equal(overview.widgets[2].config?.layout, 'row');
  assert.equal(overview.widgets[2].config?.sparklines, true);

  const notifications = byId.get('notifications-hub');
  assert.ok(notifications);
  assert.equal(notifications.category, 'dashboards');
  assert.deepEqual(
    notifications.widgets.map((w) => w.type),
    ['notifications', 'controls', 'clock'],
  );

  const mediaVis = byId.get('media-visualizer');
  assert.ok(mediaVis);
  assert.equal(mediaVis.category, 'media');
  assert.deepEqual(
    mediaVis.widgets.map((w) => w.type),
    ['media', 'visualizer', 'deck'],
  );
  assert.equal(mediaVis.widgets[0].config?.showVisualizer, false);
  assert.equal(mediaVis.widgets[1].config?.mode, 'both');
  assert.equal((mediaVis.widgets[2].config?.buttons as unknown[]).length, 6);

  const controls = byId.get('quick-controls');
  assert.ok(controls);
  assert.equal(controls.category, 'controls');
  assert.deepEqual(
    controls.widgets.map((w) => w.type),
    ['controls', 'metrics', 'battery'],
  );
  assert.equal(controls.widgets[1].config?.layout, 'quad');
});

test('instantiateTemplatePage produces collision-free IDs and rescales cleanly to 18x9 and 24x12', () => {
  const overview = getTemplates().find((tpl) => tpl.id === 'phonebox-overview')!;
  const existing = ['phonebox-overview', 'phonebox-overview-clock', 'phonebox-overview-2'];

  const page18 = instantiateTemplatePage(
    overview,
    {
      name: 'Desk Overview',
      category: 'Dashboards',
      grid: '18x9',
      theme: 'amoled',
    },
    existing,
  );

  assert.equal(page18.id, 'phonebox-overview-3');
  assert.equal(page18.name, 'Desk Overview');
  assert.equal(page18.category, 'Dashboards');
  assert.equal(page18.grid, '18x9');
  assert.equal(page18.theme, 'amoled');
  assert.equal(page18.widgets.length, 3);
  assert.equal(new Set(page18.widgets.map((w) => w.id)).size, 3);
  assert.equal(validatePageLayout(page18.widgets, '18x9').valid, true);

  // Verify rescaling to 24x12 preserves non-overlapping bounds and doubles coordinates.
  const page24 = instantiateTemplatePage(overview, { grid: '24x12' }, []);
  assert.equal(page24.grid, '24x12');
  assert.equal(validatePageLayout(page24.widgets, '24x12').valid, true);
  assert.deepEqual(
    page24.widgets.map((w) => [w.x, w.y, w.w, w.h]),
    [
      [0, 0, 12, 8],
      [12, 0, 12, 8],
      [0, 8, 24, 4],
    ],
  );

  // Included widget subset filtering works and leaves source template untouched.
  const filtered = instantiateTemplatePage(overview, { includedWidgetIndices: [0, 2] }, []);
  assert.deepEqual(
    filtered.widgets.map((w) => w.type),
    ['clock', 'metrics'],
  );
  assert.equal(overview.widgets.length, 3);
});

test('instantiateTemplatePage handles blank pages and validatePageLayout catches errors', () => {
  const blank = instantiateTemplatePage(null, { name: 'Custom Blank', grid: '18x9', category: 'Work' }, ['page']);
  assert.equal(blank.id, 'page-2');
  assert.equal(blank.name, 'Custom Blank');
  assert.equal(blank.grid, '18x9');
  assert.equal(blank.category, 'Work');
  assert.deepEqual(blank.widgets, []);
  assert.equal(validatePageLayout(blank.widgets, '18x9').valid, true);

  const overlapping = validatePageLayout(
    [
      { x: 0, y: 0, w: 6, h: 4 },
      { x: 4, y: 2, w: 4, h: 3 },
    ],
    '12x6',
  );
  assert.equal(overlapping.valid, false);
  assert.deepEqual(overlapping.overlaps, [[0, 1]]);
  assert.deepEqual(overlapping.collidingIndices, [0, 1]);

  const outOfBounds = validatePageLayout(
    [
      { x: 10, y: 0, w: 4, h: 3 },
      { x: 0, y: 0, w: 0, h: 2 },
    ],
    gridOf('12x6'),
  );
  assert.equal(outOfBounds.valid, false);
  assert.deepEqual(outOfBounds.outOfBounds, [0]);
  assert.deepEqual(outOfBounds.invalidSize, [1]);
});

test('BUILTIN_PROFILES includes phonebox and preserves user configs on ensureProfiles/switchProfile', () => {
  const phonebox = BUILTIN_PROFILES.find((p) => p.id === 'phonebox');
  assert.ok(phonebox, "Expected built-in profile 'phonebox'");
  assert.equal(phonebox.name, 'PhoneBox Desk');
  assert.ok(phonebox.pages.length >= 3);

  for (const profile of BUILTIN_PROFILES) {
    for (const page of profile.pages) {
      const res = validatePageLayout(page.widgets, page.grid ?? '12x6');
      assert.equal(
        res.valid,
        true,
        `Profile '${profile.id}' page '${page.id}' failed validation: ${JSON.stringify(res)}`,
      );
    }
  }

  const userConfig: Config = {
    port: 9420,
    openOnConnect: true,
    activeProfile: 'general',
    theme: 'ultimate',
    pages: [
      {
        id: 'user-home',
        name: 'My Custom Home',
        widgets: [{ id: 'u-clock', type: 'clock', x: 0, y: 0, w: 6, h: 6 }],
      },
    ],
  };

  const seeded = ensureProfiles(userConfig);
  assert.ok(seeded.some((p) => p.id === 'phonebox'));
  const seededGeneral = seeded.find((p) => p.id === 'general');
  assert.equal(seededGeneral?.pages[0].name, 'My Custom Home');

  const switchedToPhonebox = switchProfile(userConfig, 'phonebox');
  assert.equal(switchedToPhonebox.activeProfile, 'phonebox');
  assert.equal(switchedToPhonebox.pages[0].id, 'pb-overview');

  const switchedBack = switchProfile(switchedToPhonebox, 'general');
  assert.equal(switchedBack.activeProfile, 'general');
  assert.equal(switchedBack.pages[0].name, 'My Custom Home');
});

test('all templates & key grids rescale cleanly across 18x9 and 24x12 and handle edge inputs', () => {
  const all = [...getTemplates(), ...getKeyGrids()];
  for (const tpl of all) {
    for (const grid of ['18x9', '24x12'] as const) {
      const page = instantiateTemplatePage(tpl, { grid }, []);
      const res = validatePageLayout(page.widgets, grid);
      assert.equal(
        res.valid,
        true,
        `Template '${tpl.id}' failed rescaling to ${grid}: ${JSON.stringify(res)}`,
      );
    }
  }

  // Duplicate page/widget IDs and empty/whitespace custom names fall back cleanly.
  const overview = getTemplates().find((tpl) => tpl.id === 'phonebox-overview')!;
  const dup = instantiateTemplatePage(
    overview,
    { name: '   ', category: '  ', theme: '' },
    ['phonebox-overview', 'phonebox-overview-2', 'phonebox-overview-3-clock'],
  );
  assert.equal(dup.id, 'phonebox-overview-3');
  assert.equal(dup.name, 'PhoneBox Dashboard');
  assert.equal(dup.category, undefined);
  assert.equal(dup.theme, undefined);
  assert.equal(dup.widgets[0].id, 'phonebox-overview-3-clock-2');

  // Toggling off all widgets yields a valid empty page.
  const noneSelected = instantiateTemplatePage(overview, { includedWidgetIndices: [] }, []);
  assert.equal(noneSelected.widgets.length, 0);
  assert.equal(validatePageLayout(noneSelected.widgets, '12x6').valid, true);

  // validatePageLayout catches NaN, negative origins, and zero/negative dimensions.
  assert.deepEqual(validatePageLayout([{ x: Number.NaN, y: 0, w: 2, h: 2 }], '12x6').invalidSize, [0]);
  assert.deepEqual(validatePageLayout([{ x: -1, y: 0, w: 2, h: 2 }], '12x6').outOfBounds, [0]);
  assert.deepEqual(validatePageLayout([{ x: 0, y: 0, w: 2, h: -1 }], '12x6').invalidSize, [0]);
  assert.equal(
    validatePageLayout(
      [
        { x: 0, y: 0, w: 6, h: 6 },
        { x: 6, y: 0, w: 6, h: 6 },
      ],
      '12x6',
    ).valid,
    true,
  );
});

test('getTemplates() and getKeyGrids() default to English names and descriptions when tr is omitted', () => {
  const templates = getTemplates();
  const byId = new Map(templates.map((tpl) => [tpl.id, tpl]));

  assert.equal(byId.get('phonebox-overview')?.name, 'PhoneBox Dashboard');
  assert.equal(byId.get('notifications-hub')?.name, 'Messaging & Notifications');
  assert.equal(byId.get('media-visualizer')?.name, 'Media & Visualizer');
  assert.equal(byId.get('quick-controls')?.name, 'Quick System Controls');
  assert.equal(byId.get('premiere')?.name, 'Video editing · Premiere Pro');
  assert.equal(byId.get('code')?.name, 'Coding');
  assert.equal(byId.get('monitor')?.name, 'Computer overview');

  const grids = getKeyGrids();
  assert.equal(grids[0]?.name, 'Grid 3 × 2');
  assert.ok(grids[0]?.about.includes('6 keys, pack cotton'));

  const czechMarker = /[ěščřžýáíéúůďťň]/i;
  for (const tpl of [...templates, ...grids]) {
    assert.equal(czechMarker.test(tpl.name), false, `Template '${tpl.id}' leaked Czech text in name: ${tpl.name}`);
    assert.equal(czechMarker.test(tpl.about), false, `Template '${tpl.id}' leaked Czech text in about: ${tpl.about}`);
  }
});
