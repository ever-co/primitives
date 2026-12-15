// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
export type ErrorDetail = string | number | boolean | null;
export type ErrorDetails = Readonly<Record<string, ErrorDetail>>;

export interface ErrorData<Code extends string = string> {
  readonly code: Code;
  readonly message: string;
  readonly details: ErrorDetails;
}

function copyDetails(details: ErrorDetails): ErrorDetails {
  if (!details || typeof details !== 'object' ||
      (Object.getPrototypeOf(details) !== Object.prototype && Object.getPrototypeOf(details) !== null)) {
    throw new TypeError('Expected a plain object for error details');
  }
  const entries = Object.entries(details);
  for (const [, value] of entries) {
    if (value !== null && typeof value !== 'string' && typeof value !== 'boolean' && !Number.isFinite(value)) {
      throw new TypeError('Expected finite numbers, strings, booleans or null');
    }
  }
  return Object.freeze(Object.fromEntries(entries));
}

/** A stable domain code is independent of the transport, status and display language. */
export class DomainError<Code extends string = string> extends Error implements ErrorData<Code> {
  readonly code: Code;
  readonly details: ErrorDetails;

  constructor(code: Code, message: string, details: ErrorDetails = {}) {
    super(message);
    if (typeof code !== 'string' || code.length > 80 || !/^[A-Z][A-Z0-9]*(?:_[A-Z0-9]+)*$/.test(code)) {
      throw new TypeError('Invalid domain error code');
    }
    this.name = 'DomainError';
    this.code = code;
    this.details = copyDetails(details);
  }

  toJSON(): ErrorData<Code> {
    return { code: this.code, message: this.message, details: this.details };
  }
}

/** Check a live exception. Treat decoded JSON as untrusted input. */
export function isDomainError(value: unknown): value is DomainError {
  return value instanceof DomainError;
}
