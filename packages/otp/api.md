# API report

## dist/index.d.cts

```ts
type Bytes = Uint8Array<ArrayBuffer>;
export type EntropySource = (size: number) => Uint8Array;
export declare const TOTP_PERIOD_SECONDS = 30;
export declare const TOTP_DIGITS = 6;
export declare const TOTP_SECRET_BYTES = 20;
export declare const RECOVERY_CODE_COUNT = 10;
export declare function encodeBase32(input: Uint8Array): string;
export declare function decodeBase32(input: string): Bytes;
export declare function generateTotpSecret(source: EntropySource): string;
export interface Enrollment {
  readonly issuer: string;
  readonly accountName: string;
  readonly secret: string;
}
/** Treat the returned enrollment URI as sensitive data. */
export declare function buildOtpauthUrl(input: Enrollment): string;
export declare function timeStepAt(epochMs: number): number;
export declare function normalizeTotpCode(input: string | null | undefined): string;
/** Consume the matching step with an atomic conditional write before granting access. */
export declare function matchingTimeStep(secret: string, input: string | null | undefined, epochMs: number, lastAccepted?: number | null): Promise<number | null>;
export declare function generateRecoveryCodes(source: EntropySource, count?: number): string[];
export declare function normalizeRecoveryCode(input: string | null | undefined): string;
export declare function hashRecoveryCode(input: string): Promise<string>;
/** Return a digest for atomic removal within the caller's current enrollment. */
export declare function findRecoveryCodeHash(hashes: readonly string[], input: string | null | undefined): Promise<string | null>;
export {};
```

## dist/index.d.ts

```ts
type Bytes = Uint8Array<ArrayBuffer>;
export type EntropySource = (size: number) => Uint8Array;
export declare const TOTP_PERIOD_SECONDS = 30;
export declare const TOTP_DIGITS = 6;
export declare const TOTP_SECRET_BYTES = 20;
export declare const RECOVERY_CODE_COUNT = 10;
export declare function encodeBase32(input: Uint8Array): string;
export declare function decodeBase32(input: string): Bytes;
export declare function generateTotpSecret(source: EntropySource): string;
export interface Enrollment {
  readonly issuer: string;
  readonly accountName: string;
  readonly secret: string;
}
/** Treat the returned enrollment URI as sensitive data. */
export declare function buildOtpauthUrl(input: Enrollment): string;
export declare function timeStepAt(epochMs: number): number;
export declare function normalizeTotpCode(input: string | null | undefined): string;
/** Consume the matching step with an atomic conditional write before granting access. */
export declare function matchingTimeStep(secret: string, input: string | null | undefined, epochMs: number, lastAccepted?: number | null): Promise<number | null>;
export declare function generateRecoveryCodes(source: EntropySource, count?: number): string[];
export declare function normalizeRecoveryCode(input: string | null | undefined): string;
export declare function hashRecoveryCode(input: string): Promise<string>;
/** Return a digest for atomic removal within the caller's current enrollment. */
export declare function findRecoveryCodeHash(hashes: readonly string[], input: string | null | undefined): Promise<string | null>;
export {};
```
