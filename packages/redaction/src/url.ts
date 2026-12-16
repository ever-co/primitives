// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

export const REDACTED_MARKER = '[redacted]';

const SHARE_PATH = /(\/share\/)[A-Za-z0-9_-]{16,}/g;

const SECRET_QUERY = /([?&;](?:token|view_?session)=)[^&#\s]*/gi;

const BEARER = /(\bBearer\s+)[A-Za-z0-9._~+/=-]+/gi;

const JSON_SECRET = /("(?:token|viewSession|view_session)"\s*:\s*")(?:[^"\\]|\\.)*(")/gi;

export function redactSecretUrl<T extends string | null | undefined>(url: T): T {
  if (typeof url !== 'string' || url.length === 0) return url;
  return url
    .replace(SHARE_PATH, `$1${REDACTED_MARKER}`)
    .replace(SECRET_QUERY, `$1${REDACTED_MARKER}`) as T;
}

export function redactSecretValue<T extends string | null | undefined>(text: T): T {
  if (typeof text !== 'string' || text.length === 0) return text;
  return redactSecretUrl(text)
    .replace(BEARER, `$1${REDACTED_MARKER}`)
    .replace(JSON_SECRET, `$1${REDACTED_MARKER}$2`) as T;
}
