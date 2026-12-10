/** Components V2 layout (spec §8.14): text, sections, media, files, separators, containers. */

import type * as wit from 'zaun:bot/types@1.1.0';
import { ZaunValidationError } from '../errors.js';
import { Limits } from '../limits.js';
import { color, count, text } from '../validate.js';
import { ActionRowBuilder, ButtonBuilder } from './components.js';

/** Type 10: Markdown text. */
export class TextDisplayBuilder {
  content = '';
  setContent(content: string): this {
    this.content = text('text_display.content', content, 1, Limits.textDisplayTotal);
    return this;
  }
  toWit(): wit.TextDisplay {
    text('text_display.content', this.content, 1, Limits.textDisplayTotal);
    return { id: undefined, content: this.content };
  }
}

/** Type 11: a small picture, an image attachment of the same message. */
export class ThumbnailBuilder {
  private media = '';
  private description?: string;
  private spoiler = false;
  setMedia(attachmentId: string): this {
    this.media = attachmentId;
    return this;
  }
  setDescription(description: string): this {
    this.description = text('thumbnail.description', description, 1, Limits.mediaDescription);
    return this;
  }
  setSpoiler(spoiler = true): this {
    this.spoiler = spoiler;
    return this;
  }
  toWit(): wit.Thumbnail {
    if (!this.media) throw new ZaunValidationError('thumbnail.media', 'needs an attachment id');
    return { id: undefined, media: this.media, description: this.description, spoiler: this.spoiler };
  }
}

/** Type 9: one to three texts with a button or thumbnail beside them. */
export class SectionBuilder {
  private texts: TextDisplayBuilder[] = [];
  private accessory?: ButtonBuilder | ThumbnailBuilder;

  addTextDisplayComponents(...texts: TextDisplayBuilder[]): this {
    this.texts.push(...texts);
    return this;
  }
  setButtonAccessory(button: ButtonBuilder): this {
    this.accessory = button;
    return this;
  }
  setThumbnailAccessory(thumbnail: ThumbnailBuilder): this {
    this.accessory = thumbnail;
    return this;
  }
  toWit(): wit.Section {
    count('section.components', this.texts.length, 1, Limits.sectionTexts);
    if (!this.accessory) throw new ZaunValidationError('section.accessory', 'needs a button or a thumbnail');
    const accessory: wit.SectionAccessory = this.accessory instanceof ButtonBuilder
      ? { tag: 'button', val: this.accessory.toWit() }
      : { tag: 'thumbnail', val: this.accessory.toWit() };
    return { id: undefined, components: this.texts.map((t) => t.toWit()), accessory };
  }
}

/** One picture of a gallery. */
export interface MediaGalleryItem {
  media: string;
  description?: string;
  spoiler?: boolean;
}

/** Type 12: up to ten pictures. */
export class MediaGalleryBuilder {
  private items: MediaGalleryItem[] = [];
  addItems(...items: MediaGalleryItem[]): this {
    for (const i of items) if (i.description) text('media_gallery.items.description', i.description, 1, Limits.mediaDescription);
    this.items.push(...items);
    return this;
  }
  toWit(): wit.MediaGallery {
    count('media_gallery.items', this.items.length, 1, Limits.mediaGalleryItems);
    return {
      id: undefined,
      items: this.items.map((i) => ({ media: i.media, description: i.description, spoiler: i.spoiler ?? false })),
    };
  }
}

/** Type 13: one attached file. */
export class FileBuilder {
  private file = '';
  private spoiler = false;
  setFile(attachmentId: string): this {
    this.file = attachmentId;
    return this;
  }
  setSpoiler(spoiler = true): this {
    this.spoiler = spoiler;
    return this;
  }
  toWit(): wit.File {
    if (!this.file) throw new ZaunValidationError('file.file', 'needs an attachment id');
    return { id: undefined, file: this.file, spoiler: this.spoiler };
  }
}

/** Separator spacing (the protocol's numbers). */
export const SeparatorSpacingSize = { Small: 1, Large: 2 } as const;
export type SeparatorSpacingSize = (typeof SeparatorSpacingSize)[keyof typeof SeparatorSpacingSize];

/** Type 14. */
export class SeparatorBuilder {
  private divider = true;
  private spacing: SeparatorSpacingSize = SeparatorSpacingSize.Small;
  setDivider(divider = true): this {
    this.divider = divider;
    return this;
  }
  setSpacing(spacing: SeparatorSpacingSize): this {
    this.spacing = spacing;
    return this;
  }
  toWit(): wit.Separator {
    return { id: undefined, divider: this.divider, spacing: this.spacing === 2 ? 'large' : 'small' };
  }
}

/** What a container (and a V2 message) may hold. */
export type ContainerComponent =
  | ActionRowBuilder | TextDisplayBuilder | SectionBuilder | MediaGalleryBuilder | FileBuilder | SeparatorBuilder;

/** A V2 component as the WIT `container-child` (the same shapes as top-level ones). */
export function childToWit(c: ContainerComponent): wit.ContainerChild {
  if (c instanceof ActionRowBuilder) return { tag: 'action-row', val: c.toWit() };
  if (c instanceof TextDisplayBuilder) return { tag: 'text-display', val: c.toWit() };
  if (c instanceof SectionBuilder) return { tag: 'section', val: c.toWit() };
  if (c instanceof MediaGalleryBuilder) return { tag: 'media-gallery', val: c.toWit() };
  if (c instanceof FileBuilder) return { tag: 'file', val: c.toWit() };
  return { tag: 'separator', val: c.toWit() };
}

/** Type 17: a box around other components, with an optional accent colour. */
export class ContainerBuilder {
  private children: ContainerComponent[] = [];
  private accent?: number;
  private spoiler = false;

  addComponents(...children: ContainerComponent[]): this {
    this.children.push(...children);
    return this;
  }
  addTextDisplayComponents(...texts: TextDisplayBuilder[]): this {
    return this.addComponents(...texts);
  }
  addSectionComponents(...sections: SectionBuilder[]): this {
    return this.addComponents(...sections);
  }
  addActionRowComponents(...rows: ActionRowBuilder[]): this {
    return this.addComponents(...rows);
  }
  addSeparatorComponents(...separators: SeparatorBuilder[]): this {
    return this.addComponents(...separators);
  }
  addMediaGalleryComponents(...galleries: MediaGalleryBuilder[]): this {
    return this.addComponents(...galleries);
  }
  addFileComponents(...files: FileBuilder[]): this {
    return this.addComponents(...files);
  }
  setAccentColor(value: number | `#${string}`): this {
    this.accent = color('container.accent_color', value);
    return this;
  }
  setSpoiler(spoiler = true): this {
    this.spoiler = spoiler;
    return this;
  }
  toWit(): wit.Container {
    return { id: undefined, components: this.children.map(childToWit), accentColor: this.accent, spoiler: this.spoiler };
  }
}

/** Any top-level message component. */
export type TopLevelComponent = ContainerComponent | ContainerBuilder;

/** A top-level component as the WIT `component`. */
export function componentToWit(c: TopLevelComponent): wit.Component {
  if (c instanceof ContainerBuilder) return { tag: 'container', val: c.toWit() };
  return childToWit(c) as wit.Component;
}
