// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import table from './characters.json';

let starts: number[] | undefined;

/**
 * Whether every character of the text has a meaning in the one version of Unicode that packages use. What the
 * runtime knows does not count, so the answer stays the same when the runtime is updated.
 */
export function isAssigned(text: string): boolean {
  for (const character of text) {
    const code = character.codePointAt(0)!;
    if (code < table.runs[0]!) continue;
    if (!starts) {
      let start = 0;
      starts = table.runs.map(length => (start += length) - length);
    }
    let [low, high] = [0, starts.length];
    while (high - low > 1) {
      const middle = (low + high) >> 1;
      if (starts[middle]! <= code) low = middle;
      else high = middle;
    }
    // Runs of characters with and without a meaning take turns. The first one has a meaning.
    if (low % 2 === 1) return false;
  }
  return true;
}
