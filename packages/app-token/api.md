# API report

## dist/index.d.cts

```ts
/** Supplied by the host, never derived from the request or token. */
export interface AppScope {
  readonly issuer: string;
  readonly appId: string;
  readonly environment: string;
}
export interface AppIdentity {
  readonly iss: string;
  readonly aud: string;
  readonly sub: string;
  readonly kind: 'person' | 'service' | 'agent' | 'nobody';
  readonly act?: Readonly<{
    kind: 'agent' | 'service';
    sub: string;
  }>;
  readonly email?: string;
  readonly email_verified?: boolean;
  readonly name?: string;
  readonly picture?: string;
  readonly roles: readonly string[];
  readonly wks: string;
  readonly env: string;
  readonly sid?: string;
  readonly release?: string;
  readonly iat: number;
  readonly nbf: number;
  readonly exp: number;
  readonly jti: string;
}
export type IdentityCheck = {
  readonly ok: true;
  readonly identity: AppIdentity;
} | {
  readonly ok: false;
  readonly code: 'invalid_identity' | 'unknown_key';
};
/**
 * Verify a compact X-Ever-Identity against the gateway's public key set.
 * Supply Unix seconds. Only an unknown key warrants one fresh key-set lookup.
 */
export declare function verifyAppIdentity(token: string, keySet: unknown, scope: AppScope, now: number): Promise<IdentityCheck>;
```

## dist/index.d.ts

```ts
/** Supplied by the host, never derived from the request or token. */
export interface AppScope {
  readonly issuer: string;
  readonly appId: string;
  readonly environment: string;
}
export interface AppIdentity {
  readonly iss: string;
  readonly aud: string;
  readonly sub: string;
  readonly kind: 'person' | 'service' | 'agent' | 'nobody';
  readonly act?: Readonly<{
    kind: 'agent' | 'service';
    sub: string;
  }>;
  readonly email?: string;
  readonly email_verified?: boolean;
  readonly name?: string;
  readonly picture?: string;
  readonly roles: readonly string[];
  readonly wks: string;
  readonly env: string;
  readonly sid?: string;
  readonly release?: string;
  readonly iat: number;
  readonly nbf: number;
  readonly exp: number;
  readonly jti: string;
}
export type IdentityCheck = {
  readonly ok: true;
  readonly identity: AppIdentity;
} | {
  readonly ok: false;
  readonly code: 'invalid_identity' | 'unknown_key';
};
/**
 * Verify a compact X-Ever-Identity against the gateway's public key set.
 * Supply Unix seconds. Only an unknown key warrants one fresh key-set lookup.
 */
export declare function verifyAppIdentity(token: string, keySet: unknown, scope: AppScope, now: number): Promise<IdentityCheck>;
```
