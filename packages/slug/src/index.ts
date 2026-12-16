// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { DomainError } from '@ever-co/errors';

export type SlugProfile = 'compact' | 'separated' | 'identifier' | 'fold' | 'international';

export interface SlugBounds {
  readonly minLength?: number;
  readonly maxLength?: number;
}

export type SlugViolation = 'too_short' | 'too_long' | 'character' | 'edge' | 'repeated';

const letters: Readonly<Record<string, string>> = {
  а: 'a', б: 'b', в: 'v', г: 'g', ґ: 'g', д: 'd', ђ: 'dj', е: 'e',
  ё: 'yo', є: 'ye', ж: 'zh', з: 'z', ѕ: 'dz', и: 'i', і: 'i', ї: 'yi',
  й: 'y', ј: 'j', к: 'k', л: 'l', љ: 'lj', м: 'm', н: 'n', њ: 'nj',
  о: 'o', п: 'p', р: 'r', с: 's', т: 't', ћ: 'c', у: 'u', ў: 'u',
  ф: 'f', х: 'h', ц: 'ts', ч: 'ch', џ: 'dz', ш: 'sh', щ: 'sht', ъ: 'a',
  ы: 'y', ь: '', э: 'e', ю: 'yu', я: 'ya', α: 'a', β: 'v', γ: 'g',
  δ: 'd', ε: 'e', ζ: 'z', η: 'i', θ: 'th', ι: 'i', κ: 'k', λ: 'l',
  μ: 'm', ν: 'n', ξ: 'x', ο: 'o', π: 'p', ρ: 'r', σ: 's', ς: 's',
  τ: 't', υ: 'y', φ: 'f', χ: 'ch', ψ: 'ps', ω: 'o',
};

function invalid(): never {
  throw new DomainError('VALIDATION_FAILED', 'Invalid slug input, profile or length bound.');
}

function requireText(input: string): void {
  if (typeof input !== 'string' || /[\uD800-\uDFFF]/u.test(input)) invalid();
}

/** Select the profile explicitly when preserving a stored identifier. The result can be empty. */
export function slugify(input: string, profile: SlugProfile): string {
  requireText(input);
  let text: string;
  switch (profile) {
    case 'fold':
      text = input.normalize('NFKD').toLowerCase().trim();
      break;
    case 'international':
      text = input.normalize('NFKD').replace(/\p{M}+/gu, '').toLowerCase();
      break;
    case 'compact':
    case 'separated':
    case 'identifier':
      text = input.toLowerCase();
      break;
    default:
      return invalid();
  }

  const out: string[] = [];
  let pending = false;
  for (const char of text) {
    const value = profile === 'international' ? (letters[char] ?? char) : char;
    if (!value) continue;
    if (/^[a-z0-9]+$/.test(value) || (profile === 'fold' && value === '_')) {
      if (pending) out.push('-');
      out.push(value);
      pending = false;
    } else if (char === '-' || /\s/.test(char) || profile === 'international' ||
        profile === 'identifier' || (char === '_' && profile === 'separated')) {
      pending = out.length > 0 || profile === 'fold';
    }
  }
  if (pending && profile === 'fold') out.push('-');
  return out.join('');
}

function positive(value: number): void {
  if (!Number.isSafeInteger(value) || value < 1) invalid();
}

/** Check strict lowercase ASCII segments. Length is measured in UTF-16 code units. */
export function slugViolation(value: string, bounds: SlugBounds = {}): SlugViolation | null {
  requireText(value);
  if (!bounds || typeof bounds !== 'object' || Array.isArray(bounds)) invalid();
  const { minLength = 1, maxLength = Number.MAX_SAFE_INTEGER } = bounds;
  positive(minLength);
  positive(maxLength);
  if (maxLength < minLength) invalid();
  if (value.length < minLength) return 'too_short';
  if (value.length > maxLength) return 'too_long';
  if (/[^a-z0-9-]/.test(value)) return 'character';
  if (value.startsWith('-') || value.endsWith('-')) return 'edge';
  return value.includes('--') ? 'repeated' : null;
}

/** Limit a strict slug without leaving a trailing hyphen. An empty input stays empty. */
export function truncateSlug(value: string, maxLength: number): string {
  positive(maxLength);
  if (value !== '' && slugViolation(value)) invalid();
  const prefix = value.slice(0, maxLength);
  return prefix.endsWith('-') ? prefix.slice(0, -1) : prefix;
}

/** Stable label for a host fallback. This short hash cannot guarantee uniqueness. */
export function slugHash(value: string): string {
  requireText(value);
  let hash = 0x811c9dc5;
  for (const char of value) hash = Math.imul(hash ^ (char.codePointAt(0) ?? 0), 0x01000193);
  return (hash >>> 0).toString(36).padStart(7, '0');
}
