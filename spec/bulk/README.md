# Bulk request planning

Decide which positions in a decoded JSON request can reach an item handler. The result contains indexes and operation names only for runnable items. The caller retains the original payload, checks authorization and enforces the transaction boundary.

## Input and validation order

The host can supply a positive integer `cap` through 2147483647 (default 500) and a `required` map from operation to an ordered array of nonempty field names. An explicit array replaces the default for that operation, including when empty. Unknown operation keys are invalid. Validate these options before the request. The default required list is `["id"]` for update and delete and empty for create and upsert.

1. Require a named request object and a nonempty `items` array. Check its length against the cap before inspecting any item.
2. Optional `mode` is upsert (default) or replace. Optional `atomic` and `dryRun` are booleans, both false by default. Null never selects a default here.
3. Inspect each item in input order. Require a named object. Its optional `op` is create, update, delete or upsert. Omission selects upsert independently of mode. Check only the first missing field for that operation. Presence requires a non-null own data field. Zero, false and empty text all count. The host still validates field values.
4. Record at most one issue per zero-based position. Use `invalidItem` for a malformed item with null field, `invalidOperation` with field op, or `missingField` with the first missing key. Keep all issue positions in order.
5. The `strategy` is refuse if no item is valid or if any item of an atomic request is invalid. Then `pending` is empty. Otherwise queue valid positions in their original order. Choose preview for a dry run, atomic for a single transaction and individual for independent operations. Return the selected mode and both flags even when refused.

The planner reads only relevant fields. Keep host policy separate from the request. Do not copy untrusted item values into errors. In JavaScript, inherited fields do not count and accessors on the inspected fields are never invoked. Treat undefined optional values as absent and sparse item positions as malformed.

| Code | Request-level failure |
| --- | --- |
| BULK_INVALID_LIMITS | Invalid cap or required field map |
| BULK_INVALID_REQUEST | Expected a named object |
| BULK_ITEMS_REQUIRED | Missing, invalid or empty items |
| BULK_LIMIT_EXCEEDED | More items than the host allows |
| BULK_INVALID_MODE | Unsupported mode |
| BULK_INVALID_ATOMIC | Invalid atomic flag |
| BULK_INVALID_DRY_RUN | Invalid dry run flag |

See the [shared examples](vectors/requests.json). The host decides whether it supports atomic execution, runs previews without writes, protects per-item work with savepoints when collecting failures in a transaction, and discards all provisional results on rollback.
