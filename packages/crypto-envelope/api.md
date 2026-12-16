# API report

## dist/index.d.cts

```ts
export interface BoundEnvelope {
  readonly prefix: string;
  readonly source: string;
  readonly aad: Uint8Array;
}
export type EnvelopeFormat = 'packed' | 'prefixed' | 'url' | 'hex' | BoundEnvelope;
/** Supply a fresh nonce for every seal under this key, including retries. */
export declare function sealEnvelope(plaintext: Uint8Array, key: Uint8Array, nonce: Uint8Array, format: EnvelopeFormat): Promise<string>;
/** Open only the expected format and context. Fail closed on any mismatch. */
export declare function openEnvelope(value: string, key: Uint8Array, format: EnvelopeFormat): Promise<Uint8Array>;
```

## dist/index.d.ts

```ts
export interface BoundEnvelope {
  readonly prefix: string;
  readonly source: string;
  readonly aad: Uint8Array;
}
export type EnvelopeFormat = 'packed' | 'prefixed' | 'url' | 'hex' | BoundEnvelope;
/** Supply a fresh nonce for every seal under this key, including retries. */
export declare function sealEnvelope(plaintext: Uint8Array, key: Uint8Array, nonce: Uint8Array, format: EnvelopeFormat): Promise<string>;
/** Open only the expected format and context. Fail closed on any mismatch. */
export declare function openEnvelope(value: string, key: Uint8Array, format: EnvelopeFormat): Promise<Uint8Array>;
```
