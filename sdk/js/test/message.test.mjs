import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ActionRowBuilder, ButtonBuilder, EmbedBuilder, TextDisplayBuilder, ZaunValidationError } from '../dist/index.js';
import { toBody } from '../dist/raw.js';

test('a string is content', () => {
  const b = toBody('hi');
  assert.equal(b.content, 'hi');
  assert.deepEqual(b.flags, { ephemeral: false, suppressEmbeds: false, suppressNotifications: false, componentsV2: false });
});

test('ephemeral, embeds and rows', () => {
  const b = toBody({ embeds: [new EmbedBuilder().setTitle('x')], components: [new ActionRowBuilder().addComponents(new ButtonBuilder().setCustomId('a').setLabel('A'))], ephemeral: true });
  assert.equal(b.flags.ephemeral, true);
  assert.equal(b.embeds.length, 1);
  assert.equal(b.components[0].tag, 'action-row');
});

test('layout components switch to V2, which allows no content', () => {
  const b = toBody({ components: [new TextDisplayBuilder().setContent('hello')] });
  assert.equal(b.flags.componentsV2, true);
  assert.throws(() => toBody({ content: 'x', components: [new TextDisplayBuilder().setContent('y')] }), /no content or embeds/);
});

test('limits', () => {
  assert.throws(() => toBody({}), ZaunValidationError);
  assert.throws(() => toBody('x'.repeat(4001)), /0–4000/);
  const rows = Array.from({ length: 6 }, (_, i) => new ActionRowBuilder().addComponents(new ButtonBuilder().setCustomId(`b${i}`).setLabel('x')));
  assert.throws(() => toBody({ components: rows }), /0–5 entries/);
});
