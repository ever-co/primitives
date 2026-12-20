// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

export interface CartPriceLine {
  readonly id: string;
  readonly quantity: string;
  readonly unitPrice: string;
  readonly isTaxInclusive: boolean;
}

export interface CartShippingMethod {
  readonly id: string;
  readonly amount: string;
  readonly isTaxInclusive: boolean;
}

export interface CartAdjustment {
  readonly ownerId: string;
  /** A negative amount is a discount and a positive amount is a fee. */
  readonly amount: string;
  /** Optional net effect. The original amount determines its direction. */
  readonly netAmount?: string;
}

export interface CartTaxLine {
  readonly ownerId: string;
  readonly amount: string;
}

export interface CartTransaction {
  readonly type: string;
  readonly amount: string;
}

export interface CartTotalsInput {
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
export interface CartTotals {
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
