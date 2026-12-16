// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

/** Locations are UTF-16 offsets after normalization. The sample never contains input bytes. */
export interface SecretMatch {
  pattern: string;
  matched: string;
  index: number;
}

// Order matters when a credential can match more than one rule.
const PATTERNS: ReadonlyArray<{ name: string; re: RegExp }> = [
  {
    name: 'generic',
    re: /\b(sk-|key-|token-|Bearer\s+)[A-Za-z0-9_-]{10,}\b/g
  },
  { name: 'aws_access_key', re: /\bAKIA[A-Z0-9]{16}\b/g },
  { name: 'github_pat_classic', re: /\bghp_[A-Za-z0-9]{36,}\b/g },
  { name: 'github_oauth', re: /\bgho_[A-Za-z0-9]{36,}\b/g },
  { name: 'github_app_token', re: /\bghs_[A-Za-z0-9]{36,}\b/g },
  { name: 'github_fine_grained_pat', re: /\bgithub_pat_[A-Za-z0-9_]{30,}\b/g },
  { name: 'gitlab_pat', re: /\bglpat-[A-Za-z0-9_-]{20,}\b/g },
  { name: 'slack_token', re: /\bxox[bp]-[A-Za-z0-9-]{10,}\b/g },
  { name: 'generic_pat', re: /\bpat_[A-Za-z0-9]{30,}\b/g },

  {
    name: 'pem_private_key',
    re: /-----BEGIN ((?:RSA |EC |DSA |OPENSSH |PGP |ENCRYPTED )?PRIVATE KEY)-----[\s\S]*?(?:-----END \1-----|(?=-----BEGIN (?:RSA |EC |DSA |OPENSSH |PGP |ENCRYPTED )?PRIVATE KEY-----)|$)/g
  },
  { name: 'google_api_key', re: /\bAIza[0-9A-Za-z_-]{35}\b/g },
  { name: 'stripe_secret_key', re: /\b(?:sk|rk)_(?:live|test)_[0-9A-Za-z]{16,}\b/g },
  { name: 'npm_token', re: /\bnpm_[A-Za-z0-9]{36,}\b/g },
  { name: 'huggingface_token', re: /\bhf_[A-Za-z0-9]{30,}\b/g },

  {
    name: 'jwt',
    re: /\beyJ[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\.[A-Za-z0-9_-]{10,}\b/g
  },
  { name: 'twilio_api_key', re: /\bSK[0-9a-fA-F]{32}\b/g }
];

function normalizeForScan(s: string): string {
  return s.normalize('NFKC').replace(/\p{Cf}/gu, '');
}

export function scanForSecrets(body: string): SecretMatch[] {
  if (!body) return [];
  const scanBody = normalizeForScan(body);
  const out: SecretMatch[] = [];
  for (const { name, re } of PATTERNS) {
    const r = new RegExp(re.source, re.flags);
    let m: RegExpExecArray | null;
    while ((m = r.exec(scanBody)) !== null) {
      out.push({
        pattern: name,
        matched: '…',
        index: m.index
      });
    }
  }
  return out;
}

export function containsSecret(body: string): boolean {
  const text = normalizeForScan(body);
  return PATTERNS.some(({ re }) => new RegExp(re.source).test(text));
}

export function redactSecrets(body: string): { cleaned: string; redactions: number } {
  if (!body) return { cleaned: body, redactions: 0 };

  // Preserve ordinary Unicode text when normalization finds no additional matches.
  const raw = redactWith(body);
  const normalized = normalizeForScan(body);
  if (normalized !== body) {
    const norm = redactWith(normalized);
    if (!raw.redactions) return norm.redactions ? norm : raw;
    // A format character can split a recognized value after its minimum length.
    // If neither representation proves coverage, discard the entire ambiguous input.
    if (norm.redactions && normalizeForScan(raw.cleaned) !== norm.cleaned) {
      return { cleaned: '[redacted secret]', redactions: 1 };
    }
  }
  return raw;
}

function redactWith(body: string): { cleaned: string; redactions: number } {
  let cleaned = body;
  let count = 0;
  for (const { re } of PATTERNS) {
    const r = new RegExp(re.source, re.flags);
    cleaned = cleaned.replace(r, () => {
      count += 1;
      return '[redacted secret]';
    });
  }
  return { cleaned, redactions: count };
}
