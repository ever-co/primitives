// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { checkForm } from './form.js';
import { compareIssues, type AppIssue } from './issues.js';

/**
 * Check a document that a YAML or JSON parser has read. It runs nothing, reads nothing else and changes nothing.
 * The issues come sorted: errors first, then by place, then by code.
 */
export function checkDocument(document: unknown): AppIssue[] {
  return checkForm(document).sort(compareIssues);
}
