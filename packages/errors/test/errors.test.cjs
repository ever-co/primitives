// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
'use strict';
const { DomainError, isDomainError } = require('../dist/index.cjs');

describe('DomainError reporting', () => {
  test('includes stack trace', () => {
    const err = new DomainError('ERR_TEST', 'message');
    expect(err.stack).toBeDefined();
    expect(typeof err.stack).toBe('string');
    expect(err.stack).toContain('DomainError');
  });

  test('excludes stack from JSON serialization', () => {
    const err = new DomainError('ERR_TEST', 'message');
    const json = err.toJSON();
    expect(json).not.toHaveProperty('stack');
    expect(JSON.parse(JSON.stringify(err))).toEqual({ code: 'ERR_TEST', message: 'message', details: {} });
  });

  test('details are frozen', () => {
    const err = new DomainError('ERR_TEST', 'message', { key: 'value' });
    expect(Object.isFrozen(err.details)).toBe(true);
    expect(() => {
      err.details.key = 'changed';
    }).toThrow();
  });

  test('caller input is not mutated', () => {
    const input = { key: 'value' };
    const err = new DomainError('ERR_TEST', 'message', input);
    expect(err.details).not.toBe(input);
    expect(Object.isFrozen(input)).toBe(false);
    expect(input).toEqual({ key: 'value' });
  });
});

describe('DomainError details validation', () => {
  test('accepts null values', () => {
    expect(() => new DomainError('ERR_TEST', 'msg', { key: null })).not.toThrow();
  });

  test('accepts booleans', () => {
    expect(() => new DomainError('ERR_TEST', 'msg', { key: true })).not.toThrow();
  });

  test('rejects invalid nonfinite numbers', () => {
    expect(() => new DomainError('ERR_TEST', 'msg', { key: Infinity })).toThrow(TypeError);
    expect(() => new DomainError('ERR_TEST', 'msg', { key: -Infinity })).toThrow(TypeError);
    expect(() => new DomainError('ERR_TEST', 'msg', { key: NaN })).toThrow(TypeError);
  });

  test('rejects arrays', () => {
    expect(() => new DomainError('ERR_TEST', 'msg', { key: [] })).toThrow(TypeError);
  });

  test('rejects undefined field values', () => {
    expect(() => new DomainError('ERR_TEST', 'msg', { key: undefined })).toThrow(TypeError);
  });

  test('rejects non-plain objects', () => {
    const obj = Object.create(null);
    expect(() => new DomainError('ERR_TEST', 'msg', { key: obj })).toThrow(TypeError);
  });
});

describe('isDomainError', () => {
  test('returns true for DomainError instances', () => {
    expect(isDomainError(new DomainError('ERR_TEST', 'msg'))).toBe(true);
  });

  test('returns false for lookalikes', () => {
    const lookalike = { name: 'DomainError', code: 'ERR_TEST', message: 'msg' };
    expect(isDomainError(lookalike)).toBe(false);
  });

  test('returns false for other errors', () => {
    expect(isDomainError(new Error('msg'))).toBe(false);
  });

  test('returns false for primitives', () => {
    expect(isDomainError(null)).toBe(false);
    expect(isDomainError(undefined)).toBe(false);
    expect(isDomainError('string')).toBe(false);
    expect(isDomainError(123)).toBe(false);
  });
});
