# API report

## dist/index.d.cts

```ts
type AddressFamily = 4 | 6;
/** Parse an unbracketed resolver answer without hostname or URL coercions. */
export declare function publicAddressFamily(input: string): AddressFamily | null;
export declare function isPublicAddress(input: string): boolean;
export interface OutboundPolicy {
  /** Permit HTTP as well as HTTPS. Defaults to false. */
  readonly allowHttp?: boolean;
  /** Explicit host port policy. Defaults to the standard port of the URL scheme. */
  readonly allowedPorts?: readonly number[];
}
export interface ResolvedAddress {
  readonly address: string;
  readonly family: AddressFamily;
}
export type AddressResolver = (hostname: string) => Promise<readonly ResolvedAddress[]>;
export type OutboundRefusal = 'INVALID_URL' | 'UNSUPPORTED_SCHEME' | 'CREDENTIALS' | 'PORT_REFUSED' | 'HOST_REFUSED' | 'ADDRESS_REFUSED' | 'RESOLUTION_FAILED';
export type OutboundDecision = {
  readonly ok: false;
  readonly code: OutboundRefusal;
} | {
  readonly ok: true;
  readonly url: string;
  readonly hostname: string;
  readonly port: number;
  readonly addresses: readonly ResolvedAddress[];
};
/** Vet a single connection attempt. Use the returned URL and pin the approved answers at connection time. */
export declare function resolveOutboundTarget(raw: string, resolve: AddressResolver, policy?: OutboundPolicy): Promise<OutboundDecision>;
export type { AddressFamily };
```

## dist/index.d.ts

```ts
type AddressFamily = 4 | 6;
/** Parse an unbracketed resolver answer without hostname or URL coercions. */
export declare function publicAddressFamily(input: string): AddressFamily | null;
export declare function isPublicAddress(input: string): boolean;
export interface OutboundPolicy {
  /** Permit HTTP as well as HTTPS. Defaults to false. */
  readonly allowHttp?: boolean;
  /** Explicit host port policy. Defaults to the standard port of the URL scheme. */
  readonly allowedPorts?: readonly number[];
}
export interface ResolvedAddress {
  readonly address: string;
  readonly family: AddressFamily;
}
export type AddressResolver = (hostname: string) => Promise<readonly ResolvedAddress[]>;
export type OutboundRefusal = 'INVALID_URL' | 'UNSUPPORTED_SCHEME' | 'CREDENTIALS' | 'PORT_REFUSED' | 'HOST_REFUSED' | 'ADDRESS_REFUSED' | 'RESOLUTION_FAILED';
export type OutboundDecision = {
  readonly ok: false;
  readonly code: OutboundRefusal;
} | {
  readonly ok: true;
  readonly url: string;
  readonly hostname: string;
  readonly port: number;
  readonly addresses: readonly ResolvedAddress[];
};
/** Vet a single connection attempt. Use the returned URL and pin the approved answers at connection time. */
export declare function resolveOutboundTarget(raw: string, resolve: AddressResolver, policy?: OutboundPolicy): Promise<OutboundDecision>;
export type { AddressFamily };
```
