/**
 * `Pages`: a long list split into pages, with ◀ ▶ buttons whose custom ids say which page to show.
 *
 * ```ts
 * const pages = Pages.of(lines, 10);
 * i.reply(pages.reply('page', 'warns', 0));
 * client.components.add('page:', (i) => {
 *   const [key, page] = splitCustomId(i.customId).args;
 *   i.update(pagesFor(key).reply('page', key, Number(page)));
 * });
 * ```
 */

import { ActionRowBuilder } from './builders/components.js';
import { ButtonBuilder, ButtonStyle } from './builders/button.js';
import { truncate } from './format.js';
import type { MessageOptions } from './message.js';

/** Pages of text; always at least one (maybe empty) page. */
export class Pages {
  readonly pages: readonly string[];

  constructor(pages: string[]) {
    this.pages = pages.length ? pages : [''];
  }

  /** `perPage` lines a page, joined by line breaks. */
  static of(lines: readonly string[], perPage: number): Pages {
    const size = Math.max(1, Math.floor(perPage));
    const pages: string[] = [];
    for (let i = 0; i < lines.length; i += size) pages.push(lines.slice(i, i + size).join('\n'));
    return new Pages(pages);
  }

  /** As many whole lines a page as fit in `maxScalars`; a longer line is cut to fit. */
  static byLength(lines: readonly string[], maxScalars: number): Pages {
    const pages: string[] = [];
    let page: string[] = [];
    let len = 0;
    for (const raw of lines) {
      const line = truncate(raw, maxScalars);
      const n = [...line].length;
      if (page.length && len + 1 + n > maxScalars) {
        pages.push(page.join('\n'));
        page = [];
        len = 0;
      }
      len += (page.length ? 1 : 0) + n;
      page.push(line);
    }
    if (page.length) pages.push(page.join('\n'));
    return new Pages(pages);
  }

  get length(): number {
    return this.pages.length;
  }

  /** Page `index` (0-based), clamped. */
  page(index: number): string {
    return this.pages[Math.min(Math.max(0, index), this.pages.length - 1)] ?? '';
  }

  /** ◀ "Page n of N" ▶ with custom ids `'<route>:<key>:<page>'`; `undefined` for one page. */
  buttons(route: string, key: string, index: number): ActionRowBuilder | undefined {
    const n = this.pages.length;
    if (n < 2) return undefined;
    const i = Math.min(Math.max(0, index), n - 1);
    const button = (id: string, label: string, disabled: boolean) =>
      new ButtonBuilder().setStyle(ButtonStyle.Secondary).setCustomId(id).setLabel(label).setDisabled(disabled);
    return new ActionRowBuilder().addComponents(
      button(`${route}:${key}:${Math.max(0, i - 1)}`, '◀', i === 0),
      button(`${route}:${key}:${i}:at`, `Page ${i + 1} of ${n}`, true),
      button(`${route}:${key}:${i + 1}`, '▶', i + 1 >= n),
    );
  }

  /** Page `index` with its buttons, for `reply` or a click's `update`. */
  reply(route: string, key: string, index: number): MessageOptions {
    const row = this.buttons(route, key, index);
    return { content: this.page(index), components: row ? [row] : [] };
  }
}
