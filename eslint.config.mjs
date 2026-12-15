// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD
import parser from '@typescript-eslint/parser';

export default [
  { ignores: ['**/dist/**', '**/node_modules/**', '.nx/**'] },
  {
    files: ['tools/**/*.{cjs,mjs}', 'packages/**/*.ts', 'adapters/**/*.ts'],
    languageOptions: { parser, ecmaVersion: 'latest' },
    rules: { 'no-eval': 'error', 'no-implied-eval': 'error', 'no-debugger': 'error' },
  },
  {
    files: ['packages/*/src/**/*.ts'],
    rules: {
      'no-restricted-imports': ['error', { patterns: [
        '@gauzy/*', '@ever-works/*', '@ever-demand/*', '@ever-co/*/src/*', '@ever-co/*/dist/*',
        '@nestjs/*', '@mikro-orm/*', 'node:*', 'typeorm', 'mongoose', 'express', 'rxjs',
        'class-validator', 'class-transformer', 'reflect-metadata',
      ] }],
      'no-restricted-globals': ['error', 'process', 'fetch', 'XMLHttpRequest', 'WebSocket', 'crypto', 'performance'],
      'no-restricted-syntax': ['error',
        { selector: 'MemberExpression[object.name="Math"][property.name="random"]', message: 'Pass randomness explicitly' },
        { selector: 'MemberExpression[object.name="Date"][property.name="now"]', message: 'Pass a clock explicitly' },
        { selector: 'NewExpression[callee.name="Date"][arguments.length=0]', message: 'Pass time explicitly' },
      ],
    },
  },
];
