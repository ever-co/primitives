# Changelog

## 0.2.0

Add exclusive offset cursors, forward and backward windows, and connection metadata for a sliced page. Consumers with exhaustive error switches should handle the four new `PAGINATION_*` codes. Existing query parsing and keyset cursors are unchanged.

## 0.1.0

Initial release. Schema-driven query parsing, pagination, field selection and scoped resolvers.
