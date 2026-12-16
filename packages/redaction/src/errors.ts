// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { redactSecrets } from './patterns.js';

const REDACTED = '[redacted secret]';

const URL_USERINFO_RE = /:\/\/[^/\s:@]+:[^/\s@]+@/g;
const URL_SCHEME_CHAR_RE = /^[a-z0-9+.-]$/i;
const URL_SCHEME_LETTER_RE = /^[a-z]$/i;

const MASKED_PREFIXED_KEY_RE =
  /\b(?:(?:sk|rk|tvly|fc|ghp|gho|ghs|ghu|ghr|github_pat|glpat|xox[abpr]|hf|npm|pat)[-_]|AIza)[A-Za-z0-9_-]*(?:\*+|…+|\.{3,})(?:[A-Za-z0-9_-]+(?:\*+|…+|\.{3,}))*[A-Za-z0-9_-]*/g;

const TAVILY_KEY_RE = /\btvly-[A-Za-z0-9_-]{10,}/g;

const AUTH_SCHEME_RE = /\b(Bearer|Basic)(\s+)([A-Za-z0-9._~+/=-]+)/g;
const AUTH_SCHEME_PROSE = new Set([
  'auth',
  'authentication',
  'authorization',
  'credential',
  'credentials',
  'header',
  'is',
  'or',
  'realm',
  'scheme',
  'token',
  'tokens',
]);

const STAR_MASKED_TAIL_RE = /(?<!\*)\*{3,}[A-Za-z0-9_-]{2,8}\b/g;

const ELLIPSIS_MASKED_TAIL_RE = /(?:…|(?<!\.)\.{3})[A-Za-z0-9_-]{2,8}\b/g;
const KEY_WORD_RE =
  /\b(?:api[\s_-]?keys?|keys?|tokens?|secrets?|credentials?|passwords?|authorization)\b/i;

const LONG_RUN_RE = /[A-Za-z0-9+/=_-]{24,}/g;
const HEX_RE = /^[0-9a-fA-F]{32,}$/;

// Check scheme characters once per candidate address.
function redactUrlCredentials(text: string): string {
  return text.replace(URL_USERINFO_RE, (userinfo: string, offset: number) => {
    for (let at = offset - 1; at >= 0 && URL_SCHEME_CHAR_RE.test(text.charAt(at)); at -= 1) {
      if (URL_SCHEME_LETTER_RE.test(text.charAt(at))) return '://***:***@';
    }
    return userinfo;
  });
}

function redactLongRun(run: string): string {
  const segments = run.split(/[-_/]/);
  if (segments.some((segment) => HEX_RE.test(segment) && /\d/.test(segment))) return REDACTED;
  const mixed = /[A-Z]/.test(run) && /[a-z]/.test(run) && /\d/.test(run);
  if (mixed && segments.some((segment) => segment.length >= 16)) return REDACTED;
  return run;
}

export function redactErrorText(text: string): string {
  if (!text) return text;

  let out = redactUrlCredentials(text);
  out = out.replace(MASKED_PREFIXED_KEY_RE, REDACTED);
  out = out.replace(TAVILY_KEY_RE, REDACTED);
  out = out.replace(AUTH_SCHEME_RE, (whole, scheme: string, space: string, credential: string) =>
    AUTH_SCHEME_PROSE.has(credential.toLowerCase()) ? whole : `${scheme}${space}${REDACTED}`,
  );
  out = redactSecrets(out).cleaned;
  out = out.replace(STAR_MASKED_TAIL_RE, REDACTED);
  if (KEY_WORD_RE.test(out)) {
    out = out.replace(ELLIPSIS_MASKED_TAIL_RE, REDACTED);
  }
  out = out.replace(LONG_RUN_RE, redactLongRun);
  return out;
}

export type GenerationText = {
  error?: unknown;
  errorMessage?: unknown;
  warnings?: unknown;
  recentLogs?: unknown;
  logs?: unknown;
};

function redactStrings(list: unknown): unknown {
  if (!Array.isArray(list)) return list;
  let changed = false;
  const next = list.map((value) => {
    if (typeof value !== 'string') return value;
    const redacted = redactErrorText(value);
    if (redacted !== value) changed = true;
    return redacted;
  });
  return changed ? next : list;
}

function redactLogMessages(list: unknown): unknown {
  if (!Array.isArray(list)) return list;
  let changed = false;
  const next = list.map((entry) => {
    const message = (entry as { message?: unknown } | null)?.message;
    if (typeof message !== 'string') return entry;
    const redacted = redactErrorText(message);
    if (redacted === message) return entry;
    changed = true;
    return { ...(entry as object), message: redacted };
  });
  return changed ? next : list;
}

export function redactGenerationText<T extends GenerationText | null | undefined>(value: T): T {
  if (!value || typeof value !== 'object') return value;

  const updates: Partial<GenerationText> = {};
  for (const key of ['error', 'errorMessage'] as const) {
    const text = value[key];
    if (typeof text === 'string') {
      const redacted = redactErrorText(text);
      if (redacted !== text) updates[key] = redacted;
    }
  }
  const warnings = redactStrings(value.warnings);
  if (warnings !== value.warnings) updates.warnings = warnings;
  for (const key of ['recentLogs', 'logs'] as const) {
    const logs = redactLogMessages(value[key]);
    if (logs !== value[key]) updates[key] = logs;
  }

  return Object.keys(updates).length ? ({ ...value, ...updates } as T) : value;
}
