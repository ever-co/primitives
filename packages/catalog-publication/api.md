# API report

## dist/index.d.cts

```ts
import { DomainError } from "@ever-co/errors";
export type PublicationStatus = 'DRAFT' | 'ACTIVE' | 'ARCHIVED';
export type PublicationMode = 'patch' | 'replace';
export type ListingDecision = 'PRODUCT_DISABLED' | 'PRODUCT_INACTIVE' | 'PRODUCT_UNPUBLISHED' | 'VARIANT_UNPUBLISHED' | 'LISTED';
export interface ChannelStatus {
  readonly channelId: string;
  readonly status: PublicationStatus;
}
export interface Publication extends ChannelStatus {
  readonly publishedAt: number | null;
  readonly unpublishedAt: number | null;
}
export interface PublicationChange extends ChannelStatus {
  /** Optional first activation stamp when importing a publication. */
  readonly firstPublishedAt?: number | null;
}
export interface PublicationPlan {
  readonly upserts: readonly Publication[];
  readonly removed: readonly string[];
}
export interface ListingInput {
  readonly enabled: boolean;
  readonly lifecycleActive: boolean;
  readonly channelId: string;
  readonly product: readonly ChannelStatus[];
  /** Every scoped channel row for this variant. An empty set inherits the product gate. */
  readonly variant: readonly ChannelStatus[];
}
declare const messages: {
  PUBLICATION_INVALID_INPUT: string;
  PUBLICATION_INVALID_CHANNEL: string;
  PUBLICATION_INVALID_STATUS: string;
  PUBLICATION_INVALID_TIME: string;
  PUBLICATION_DUPLICATE_CHANNEL: string;
  PUBLICATION_EMPTY_PATCH: string;
  PUBLICATION_INVALID_MODE: string;
};
export type PublicationErrorCode = keyof typeof messages;
export declare class PublicationError extends DomainError<PublicationErrorCode> {
  constructor(code: PublicationErrorCode);
}
/** Decide publication only. The caller must supply complete, authorized snapshots. */
export declare function listingDecision(input: ListingInput): ListingDecision;
/** Compute all upserts and removals before any host write. Timestamps are epoch milliseconds. */
export declare function planPublications(current: readonly Publication[], changes: readonly PublicationChange[], mode: PublicationMode, now: number): PublicationPlan;
export {};
```

## dist/index.d.ts

```ts
import { DomainError } from "@ever-co/errors";
export type PublicationStatus = 'DRAFT' | 'ACTIVE' | 'ARCHIVED';
export type PublicationMode = 'patch' | 'replace';
export type ListingDecision = 'PRODUCT_DISABLED' | 'PRODUCT_INACTIVE' | 'PRODUCT_UNPUBLISHED' | 'VARIANT_UNPUBLISHED' | 'LISTED';
export interface ChannelStatus {
  readonly channelId: string;
  readonly status: PublicationStatus;
}
export interface Publication extends ChannelStatus {
  readonly publishedAt: number | null;
  readonly unpublishedAt: number | null;
}
export interface PublicationChange extends ChannelStatus {
  /** Optional first activation stamp when importing a publication. */
  readonly firstPublishedAt?: number | null;
}
export interface PublicationPlan {
  readonly upserts: readonly Publication[];
  readonly removed: readonly string[];
}
export interface ListingInput {
  readonly enabled: boolean;
  readonly lifecycleActive: boolean;
  readonly channelId: string;
  readonly product: readonly ChannelStatus[];
  /** Every scoped channel row for this variant. An empty set inherits the product gate. */
  readonly variant: readonly ChannelStatus[];
}
declare const messages: {
  PUBLICATION_INVALID_INPUT: string;
  PUBLICATION_INVALID_CHANNEL: string;
  PUBLICATION_INVALID_STATUS: string;
  PUBLICATION_INVALID_TIME: string;
  PUBLICATION_DUPLICATE_CHANNEL: string;
  PUBLICATION_EMPTY_PATCH: string;
  PUBLICATION_INVALID_MODE: string;
};
export type PublicationErrorCode = keyof typeof messages;
export declare class PublicationError extends DomainError<PublicationErrorCode> {
  constructor(code: PublicationErrorCode);
}
/** Decide publication only. The caller must supply complete, authorized snapshots. */
export declare function listingDecision(input: ListingInput): ListingDecision;
/** Compute all upserts and removals before any host write. Timestamps are epoch milliseconds. */
export declare function planPublications(current: readonly Publication[], changes: readonly PublicationChange[], mode: PublicationMode, now: number): PublicationPlan;
export {};
```
