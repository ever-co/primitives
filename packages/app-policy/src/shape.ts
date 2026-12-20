// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

export type Block = Readonly<Record<string, unknown>>;

/** What is wrong with a document, and where, as a JSON Pointer. */
export interface Problem {
  /** `protocol` and `field_unknown`: this reader is too old for the document. `form`: anything else. */
  readonly reason: 'field_unknown' | 'form' | 'protocol';
  readonly path: string;
}

/** Say what is wrong with a value. */
export type Shape = (value: unknown, path: string, found: Problem[]) => void;

export function isBlock(value: unknown): value is Block {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

const shapeOf = (isRight: (value: unknown) => boolean): Shape => (value, path, found) => {
  if (!isRight(value)) found.push({ reason: 'form', path });
};

export const text = (isRight: (text: string) => boolean): Shape => shapeOf(value => typeof value === 'string' && isRight(value));
export const like = (pattern: RegExp): Shape => text(value => pattern.test(value));
export const word = (...words: readonly string[]): Shape => text(value => words.includes(value));
export const flag: Shape = shapeOf(value => typeof value === 'boolean');
export const whole = (least: number, most = Number.MAX_SAFE_INTEGER): Shape =>
  shapeOf(value => Number.isSafeInteger(value) && value as number >= least && value as number <= most);

export const list = (entry: Shape): Shape => (value, path, found) => {
  if (!Array.isArray(value)) return void found.push({ reason: 'form', path });
  for (const [at, item] of value.entries()) entry(item, `${path}/${at}`, found);
};

/** Nothing is in this list yet. */
export const empty: Shape = list((_, path, found) => void found.push({ reason: 'field_unknown', path }));

/** A block has every field of the first list and may have those of the second one, but no other. */
export const block = (required: Readonly<Record<string, Shape>>, optional: Readonly<Record<string, Shape>> = {}): Shape => (value, path, found) => {
  if (!isBlock(value)) return void found.push({ reason: 'form', path });
  for (const [name, shape] of [...Object.entries(required), ...Object.entries(optional)]) {
    if (Object.hasOwn(value, name)) shape(value[name], `${path}/${name}`, found);
    else if (Object.hasOwn(required, name)) found.push({ reason: 'form', path: `${path}/${name}` });
  }
  for (const name of Object.keys(value).sort()) {
    if (Object.hasOwn(required, name) || Object.hasOwn(optional, name)) continue;
    found.push({ reason: 'field_unknown', path: `${path}/${name.replaceAll('~', '~0').replaceAll('/', '~1')}` });
  }
};

/** The first thing to say. A field that nobody knows comes before everything else, because it explains the rest. */
export function firstProblem(shape: Shape, value: unknown): Problem | undefined {
  // A newer document may have anything.
  if (isBlock(value) && Number.isSafeInteger(value['protocol']) && value['protocol'] as number > 1) return { reason: 'protocol', path: '/protocol' };
  const found: Problem[] = [];
  shape(value, '', found);
  return found.find(({ reason }) => reason === 'field_unknown') ?? found[0];
}
