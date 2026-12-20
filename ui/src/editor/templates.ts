// Ready-made pages offered when a page is added. A template is only a start:
// once added it is an ordinary page and everything on it can be changed.

import { getKeyGrids, getTemplates, type Template, type TemplateCategory } from '../lib/templates';
import { t } from './strings';

export type { Template, TemplateCategory };

export function templates(): Template[] {
  return getTemplates(t);
}

/**
 * Pages that are one big grid of keys, from 6 up to 48, each in one of the
 * key packs. The keys are everyday shortcuts; change any of them.
 */
export function keyGrids(): Template[] {
  return getKeyGrids(t);
}
