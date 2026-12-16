# API report

## dist/index.d.cts

```ts
export declare const WEBHOOK_TOLERANCE_SECONDS = 300;
export type WebhookBytes = string | Uint8Array;
/** Sign the exact body once per active secret, in the supplied order. */
export declare function signWebhook(raw: WebhookBytes, secrets: readonly WebhookBytes[], timestamp: number): Promise<string>;
/** Reject malformed, stale or mismatched deliveries. Supply the receiver clock in whole seconds. */
export declare function verifyWebhook(raw: WebhookBytes, header: string | null | undefined, secret: WebhookBytes, now: number, tolerance?: number): Promise<boolean>;
```

## dist/index.d.ts

```ts
export declare const WEBHOOK_TOLERANCE_SECONDS = 300;
export type WebhookBytes = string | Uint8Array;
/** Sign the exact body once per active secret, in the supplied order. */
export declare function signWebhook(raw: WebhookBytes, secrets: readonly WebhookBytes[], timestamp: number): Promise<string>;
/** Reject malformed, stale or mismatched deliveries. Supply the receiver clock in whole seconds. */
export declare function verifyWebhook(raw: WebhookBytes, header: string | null | undefined, secret: WebhookBytes, now: number, tolerance?: number): Promise<boolean>;
```
