# API report

## dist/index.d.cts

```ts
export interface BinCapacityInput {
  readonly requested: string;
  readonly capacity?: {
    readonly quantity: string;
    readonly unitDeclared: boolean;
  } | null;
  /** Capacity units per requested unit. Defaults to one. */
  readonly factor?: string | null;
}
export type BinCapacityCheck = {
  readonly status: 'NOT_SET';
  readonly requested: string;
} | {
  readonly status: 'UNIT_UNDECLARED';
  readonly requested: string;
  readonly capacity: string;
} | {
  readonly status: 'WITHIN' | 'EXCEEDED';
  readonly requested: string;
  readonly capacity: string;
  readonly converted: string;
  readonly remaining: string;
};
/** Compare a request at storage precision. An excess is advisory. */
export declare function checkBinCapacity(input: BinCapacityInput): BinCapacityCheck;
```

## dist/index.d.ts

```ts
export interface BinCapacityInput {
  readonly requested: string;
  readonly capacity?: {
    readonly quantity: string;
    readonly unitDeclared: boolean;
  } | null;
  /** Capacity units per requested unit. Defaults to one. */
  readonly factor?: string | null;
}
export type BinCapacityCheck = {
  readonly status: 'NOT_SET';
  readonly requested: string;
} | {
  readonly status: 'UNIT_UNDECLARED';
  readonly requested: string;
  readonly capacity: string;
} | {
  readonly status: 'WITHIN' | 'EXCEEDED';
  readonly requested: string;
  readonly capacity: string;
  readonly converted: string;
  readonly remaining: string;
};
/** Compare a request at storage precision. An excess is advisory. */
export declare function checkBinCapacity(input: BinCapacityInput): BinCapacityCheck;
```
