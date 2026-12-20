# API report

## dist/index.d.cts

```ts
interface CartPriceLine {
  readonly id: string;
  readonly quantity: string;
  readonly unitPrice: string;
  readonly isTaxInclusive: boolean;
}
interface CartShippingMethod {
  readonly id: string;
  readonly amount: string;
  readonly isTaxInclusive: boolean;
}
interface CartAdjustment {
  readonly ownerId: string;
  /** A negative amount is a discount and a positive amount is a fee. */
  readonly amount: string;
  /** Optional net effect. The original amount determines its direction. */
  readonly netAmount?: string;
}
interface CartTaxLine {
  readonly ownerId: string;
  readonly amount: string;
}
interface CartTransaction {
  readonly type: string;
  readonly amount: string;
}
interface CartTotalsInput {
  readonly currency: string;
  readonly currencyDecimals: number;
  readonly lines: readonly CartPriceLine[];
  readonly shippingMethods: readonly CartShippingMethod[];
  readonly lineAdjustments: readonly CartAdjustment[];
  readonly shippingAdjustments: readonly CartAdjustment[];
  readonly documentAdjustments?: readonly CartAdjustment[];
  readonly lineTaxLines: readonly CartTaxLine[];
  readonly shippingTaxLines: readonly CartTaxLine[];
  readonly creditLines?: readonly string[];
  readonly transactions?: readonly CartTransaction[];
}
/** All four balance fields are present together when either ledger is supplied. */
interface CartTotals {
  readonly currency: string;
  readonly currencyDecimals: number;
  readonly itemSubtotal: string;
  readonly itemDiscountTotal: string;
  readonly itemTaxTotal: string;
  readonly shippingSubtotal: string;
  readonly shippingDiscountTotal: string;
  readonly shippingTaxTotal: string;
  readonly discountTotal: string;
  /** The item tax only. Shipping tax is separate. */
  readonly taxTotal: string;
  readonly grandTotal: string;
  readonly creditTotal?: string;
  readonly paidTotal?: string;
  readonly refundedTotal?: string;
  /** Negative for overpayment. */
  readonly outstandingTotal?: string;
}
/** Verify a posted snapshot independently of the source ledger. */
export declare function assertCartTotals(snapshot: CartTotals): void;
/** Sum a single currency document and verify its posted components before returning them. */
export declare function calculateCartTotals(input: CartTotalsInput): CartTotals;
export type { CartAdjustment, CartPriceLine, CartShippingMethod, CartTaxLine, CartTotals, CartTotalsInput, CartTransaction };
```

## dist/index.d.ts

```ts
interface CartPriceLine {
  readonly id: string;
  readonly quantity: string;
  readonly unitPrice: string;
  readonly isTaxInclusive: boolean;
}
interface CartShippingMethod {
  readonly id: string;
  readonly amount: string;
  readonly isTaxInclusive: boolean;
}
interface CartAdjustment {
  readonly ownerId: string;
  /** A negative amount is a discount and a positive amount is a fee. */
  readonly amount: string;
  /** Optional net effect. The original amount determines its direction. */
  readonly netAmount?: string;
}
interface CartTaxLine {
  readonly ownerId: string;
  readonly amount: string;
}
interface CartTransaction {
  readonly type: string;
  readonly amount: string;
}
interface CartTotalsInput {
  readonly currency: string;
  readonly currencyDecimals: number;
  readonly lines: readonly CartPriceLine[];
  readonly shippingMethods: readonly CartShippingMethod[];
  readonly lineAdjustments: readonly CartAdjustment[];
  readonly shippingAdjustments: readonly CartAdjustment[];
  readonly documentAdjustments?: readonly CartAdjustment[];
  readonly lineTaxLines: readonly CartTaxLine[];
  readonly shippingTaxLines: readonly CartTaxLine[];
  readonly creditLines?: readonly string[];
  readonly transactions?: readonly CartTransaction[];
}
/** All four balance fields are present together when either ledger is supplied. */
interface CartTotals {
  readonly currency: string;
  readonly currencyDecimals: number;
  readonly itemSubtotal: string;
  readonly itemDiscountTotal: string;
  readonly itemTaxTotal: string;
  readonly shippingSubtotal: string;
  readonly shippingDiscountTotal: string;
  readonly shippingTaxTotal: string;
  readonly discountTotal: string;
  /** The item tax only. Shipping tax is separate. */
  readonly taxTotal: string;
  readonly grandTotal: string;
  readonly creditTotal?: string;
  readonly paidTotal?: string;
  readonly refundedTotal?: string;
  /** Negative for overpayment. */
  readonly outstandingTotal?: string;
}
/** Verify a posted snapshot independently of the source ledger. */
export declare function assertCartTotals(snapshot: CartTotals): void;
/** Sum a single currency document and verify its posted components before returning them. */
export declare function calculateCartTotals(input: CartTotalsInput): CartTotals;
export type { CartAdjustment, CartPriceLine, CartShippingMethod, CartTaxLine, CartTotals, CartTotalsInput, CartTransaction };
```
