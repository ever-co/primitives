// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { checkForm, isObject, step } from './form.js';
import { compareIssues, issueOf, type AppIssue } from './issues.js';

const mostLevels = 12;

/** Find the blocks and lists that lie too deep. It never looks further down than that. */
function tooDeep(value: unknown, path: string, level: number): AppIssue[] {
  if (!isObject(value) && !Array.isArray(value)) return [];
  if (level > mostLevels) {
    const params = { what: 'depth of nesting', bound: 'at most', limit: mostLevels, depth: level };
    return [issueOf('out_of_range', path, params)];
  }
  return Object.entries(value).flatMap(([key, child]) => tooDeep(child, path + step(key), level + 1));
}

/**
 * Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and changes nothing.
 * The issues come sorted: errors first, then by place, then by code. A document that is nested too deeply gets no
 * other issues.
 */
export function checkDocument(document: unknown): AppIssue[] {
  const deep = isObject(document) ? tooDeep(document['spec'], '/spec', 1) : [];
  return (deep.length ? deep : checkForm(document)).sort(compareIssues);
}
