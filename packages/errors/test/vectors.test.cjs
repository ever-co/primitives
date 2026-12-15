// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
const { DomainError } = require('../dist/index.cjs');
const vectors = require('../../../spec/errors/vectors/codes.json');

test.each(vectors)('code $code has validity $valid', ({ code, valid }) => {
  const create = () => new DomainError(code, 'example');
  if (valid) expect(create().code).toBe(code);
  else expect(create).toThrow(TypeError);
});
