module.exports = {
  testEnvironment: 'node',
  testMatch: ['<rootDir>/tools/**/*.test.cjs', '<rootDir>/packages/*/test/**/*.test.{cjs,ts}'],
  transform: { '^.+\\.ts$': '<rootDir>/tools/typescript.cjs' },
  clearMocks: true,
};
