# API report

## dist/index.d.cts

```ts
/** Signed, unrounded share of document tax in minor units. */
interface TaxUnitShare {
  readonly numerator: string;
  readonly denominator: string;
  /** Additional whole units the line may take in the direction of the adjustment. */
  readonly room?: string | null;
}
interface TaxShareBalance {
  readonly parts: readonly string[];
  /** Signed gap left when no eligible line can absorb the rest. */
  readonly unassigned: string;
}
/** Reconcile exact shares to the total already rounded by the caller. */
export declare function balanceTaxShares(roundedTotal: string, shares: readonly TaxUnitShare[]): TaxShareBalance;
export type TaxBasis = 'NET' | 'RUNNING_TOTAL' | 'PER_UNIT';
/** The caller supplies posting parts in calculation order, including within a rate. */
export type TaxPart = {
  readonly isCompound: boolean;
  /** Fraction of net or running amount to report as the taxable base. */
  readonly baseFactor: string;
  /** Signed percentage share of the calculated charge. */
  readonly factorPercent: string;
} & ({
  readonly amountType: 'PERCENT';
  readonly rate: string;
} | {
  readonly amountType: 'FIXED';
  readonly fixedAmount: string;
  readonly fixedCurrency: string;
});
export interface TaxLineInput {
  readonly currency: string;
  readonly decimals: number;
  readonly net: string;
  readonly quantity: string;
  readonly parts: readonly TaxPart[];
}
export interface AssessedPart {
  readonly basis: TaxBasis;
  readonly baseAmount: string;
  readonly amount: string;
}
export interface TaxAssessment {
  readonly parts: readonly AssessedPart[];
  readonly taxAmount: string;
}
/** Read the basis from stored flags. Null and absent flags use the original defaults. */
export declare function calculationBasisOf(amountType?: TaxPart['amountType'] | null, isCompound?: boolean | null): TaxBasis;
/** Calculate one resolved line. Round the base and the charge separately for each posting. */
export declare function assessTaxParts(input: TaxLineInput): TaxAssessment;
export type { TaxShareBalance, TaxUnitShare };
```

## dist/index.d.ts

```ts
/** Signed, unrounded share of document tax in minor units. */
interface TaxUnitShare {
  readonly numerator: string;
  readonly denominator: string;
  /** Additional whole units the line may take in the direction of the adjustment. */
  readonly room?: string | null;
}
interface TaxShareBalance {
  readonly parts: readonly string[];
  /** Signed gap left when no eligible line can absorb the rest. */
  readonly unassigned: string;
}
/** Reconcile exact shares to the total already rounded by the caller. */
export declare function balanceTaxShares(roundedTotal: string, shares: readonly TaxUnitShare[]): TaxShareBalance;
export type TaxBasis = 'NET' | 'RUNNING_TOTAL' | 'PER_UNIT';
/** The caller supplies posting parts in calculation order, including within a rate. */
export type TaxPart = {
  readonly isCompound: boolean;
  /** Fraction of net or running amount to report as the taxable base. */
  readonly baseFactor: string;
  /** Signed percentage share of the calculated charge. */
  readonly factorPercent: string;
} & ({
  readonly amountType: 'PERCENT';
  readonly rate: string;
} | {
  readonly amountType: 'FIXED';
  readonly fixedAmount: string;
  readonly fixedCurrency: string;
});
export interface TaxLineInput {
  readonly currency: string;
  readonly decimals: number;
  readonly net: string;
  readonly quantity: string;
  readonly parts: readonly TaxPart[];
}
export interface AssessedPart {
  readonly basis: TaxBasis;
  readonly baseAmount: string;
  readonly amount: string;
}
export interface TaxAssessment {
  readonly parts: readonly AssessedPart[];
  readonly taxAmount: string;
}
/** Read the basis from stored flags. Null and absent flags use the original defaults. */
export declare function calculationBasisOf(amountType?: TaxPart['amountType'] | null, isCompound?: boolean | null): TaxBasis;
/** Calculate one resolved line. Round the base and the charge separately for each posting. */
export declare function assessTaxParts(input: TaxLineInput): TaxAssessment;
export type { TaxShareBalance, TaxUnitShare };
```
