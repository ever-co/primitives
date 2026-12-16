// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

#[must_use]
pub fn is_scope_allowed_for_owner_type(owner: &str, scope: &str) -> bool {
    match owner {
        "COLLECTION" => matches!(scope, "ORDER" | "ITEM" | "CUSTOMER" | "CONTEXT"),
        "PRICE_LIST" => matches!(scope, "ITEM" | "CUSTOMER" | "CONTEXT"),
        "PRICE" => matches!(scope, "ITEM" | "CONTEXT"),
        "PROMOTION" => matches!(scope, "ORDER" | "ITEM" | "SHIPPING" | "CUSTOMER"),
        "PROMOTION_ACTION" => matches!(scope, "BUY" | "TARGET"),
        "SHIPPING_OPTION" => matches!(scope, "ORDER" | "ITEM"),
        "TAX_RATE" => matches!(scope, "ITEM" | "SHIPPING" | "CUSTOMER"),
        "CUSTOMER_SEGMENT" => matches!(scope, "ORDER" | "ITEM" | "CUSTOMER" | "CONTEXT"),
        "PAYMENT_PROVIDER" => matches!(scope, "ORDER" | "CUSTOMER"),
        "FULFILLMENT_OPTION" => matches!(scope, "ORDER" | "ITEM"),
        "STOCK_ALLOCATION" => matches!(scope, "ORDER" | "ITEM"),
        "APPROVAL_POLICY" => matches!(scope, "ORDER" | "ITEM" | "CUSTOMER" | "REQUEST" | "CONTEXT"),
        "WAREHOUSE_BIN" => matches!(scope, "ORDER" | "ITEM" | "CONTEXT"),
        "SELLER" => matches!(scope, "ORDER" | "ITEM" | "CONTEXT"),
        "DOCUMENT_SERIES" => matches!(scope, "ORDER" | "CUSTOMER" | "CONTEXT"),
        "DOCUMENT_RECURRENCE_SKIP" => matches!(scope, "ORDER" | "CUSTOMER" | "CONTEXT"),
        "TAX_REGIME" => matches!(
            scope,
            "ORDER" | "ITEM" | "SHIPPING" | "CUSTOMER" | "CONTEXT"
        ),
        "TAX_ITEM_OVERRIDE" => matches!(scope, "ORDER" | "SHIPPING"),
        "WEBHOOK_SUBSCRIPTION" => matches!(scope, "EVENT"),
        _ => false,
    }
}

#[must_use]
pub fn is_operator_allowed_for_type(operator: &str, kind: &str) -> bool {
    match kind {
        "STRING" => matches!(
            operator,
            "EQ" | "NEQ"
                | "IN"
                | "NOT_IN"
                | "CONTAINS"
                | "STARTS_WITH"
                | "ENDS_WITH"
                | "IS_NULL"
                | "MATCHES"
        ),
        "NUMBER" => matches!(
            operator,
            "EQ" | "NEQ" | "IN" | "NOT_IN" | "GT" | "GTE" | "LT" | "LTE" | "BETWEEN" | "IS_NULL"
        ),
        "DECIMAL" => matches!(
            operator,
            "EQ" | "NEQ" | "IN" | "NOT_IN" | "GT" | "GTE" | "LT" | "LTE" | "BETWEEN" | "IS_NULL"
        ),
        "BOOLEAN" => matches!(operator, "EQ" | "NEQ" | "IN" | "NOT_IN" | "IS_NULL"),
        "DATE" => matches!(
            operator,
            "EQ" | "NEQ" | "IN" | "NOT_IN" | "GT" | "GTE" | "LT" | "LTE" | "BETWEEN" | "IS_NULL"
        ),
        "ENUM" => matches!(operator, "EQ" | "NEQ" | "IN" | "NOT_IN" | "IS_NULL"),
        _ => false,
    }
}
