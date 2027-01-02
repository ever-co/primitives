# Package Catalog

| Package | Version | Description | Runtime dependencies |
| --- | --- | --- | --- |
| [@ever-co/app-capability](packages/app-capability/README.md) | 0.1.0 | What a target offers for web apps, and whether an app can run there | @ever-co/app-spec@workspace:^ |
| [@ever-co/app-package](packages/app-package/README.md) | 0.3.1 | Reproducible packages of web apps with strict archives and sorted JSON | None |
| [@ever-co/app-policy](packages/app-policy/README.md) | 0.2.1 | The signed document from which a gateway decides who may open which web app | @ever-co/app-package@workspace:^, @ever-co/app-route@workspace:^ |
| [@ever-co/app-route](packages/app-route/README.md) | 0.5.1 | Request decisions for a gateway in front of web apps | None |
| [@ever-co/app-spec](packages/app-spec/README.md) | 0.9.0 | Format, checks and stable issues of the document that describes a web app | @ever-co/app-route@workspace:^ |
| [@ever-co/app-token](packages/app-token/README.md) | 0.1.0 | Verify signed app identities with Web Crypto and an explicit gateway scope | None |
| [@ever-co/bin-capacity](packages/bin-capacity/README.md) | 0.1.0 | Compare a signed storage request with a bin limit and report the exact remaining capacity | @ever-co/errors@workspace:^ |
| [@ever-co/bulk](packages/bulk/README.md) | 0.1.0 | Plan ordered bulk operations and identify invalid items before execution | @ever-co/errors@workspace:^ |
| [@ever-co/cart-totals](packages/cart-totals/README.md) | 0.1.0 | Exact cart totals and order balances from priced lines, tax, shipping and settled payments | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/catalog-publication](packages/catalog-publication/README.md) | 0.1.0 | Channel publication history and product and variant visibility rules | @ever-co/errors@workspace:^ |
| [@ever-co/concurrency](packages/concurrency/README.md) | 0.1.0 | Version preconditions and conditional write outcomes with numeric entity tags | @ever-co/errors@workspace:^ |
| [@ever-co/content-screening](packages/content-screening/README.md) | 0.1.0 | Decide whether user content may be shown from the scores of any checker | @ever-co/errors@workspace:^ |
| [@ever-co/coupon-eligibility](packages/coupon-eligibility/README.md) | 0.1.0 | Check coupon windows and usage limits before redemption | @ever-co/errors@workspace:^ |
| [@ever-co/crypto-envelope](packages/crypto-envelope/README.md) | 0.1.0 | Authenticated AES-256-GCM storage envelopes with explicit wire formats | @ever-co/errors@workspace:^ |
| [@ever-co/errors](packages/errors/README.md) | 0.1.0 | Typed domain failures with stable codes and portable diagnostic data | None |
| [@ever-co/formula](packages/formula/README.md) | 0.1.0 | Typed formulas with exact decimals, bounded evaluation and extensible functions | @ever-co/regex-safety@workspace:^, @ever-co/rules@workspace:^ |
| [@ever-co/geo-distance](packages/geo-distance/README.md) | 0.1.0 | Validated geographic points, spherical distances and inclusive radius checks in millimetres | None |
| [@ever-co/idempotency](packages/idempotency/README.md) | 0.1.0 | Retry plans, request fingerprints and bounded response snapshots | @ever-co/errors@workspace:^ |
| [@ever-co/ids](packages/ids/README.md) | 0.1.0 | Sortable identifiers and UUIDv4 from caller-supplied time and entropy | @ever-co/errors@workspace:^ |
| [@ever-co/invoice-settlement](packages/invoice-settlement/README.md) | 0.1.0 | Exact invoice balances, overpayments and payment amount validation | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/job-attempts](packages/job-attempts/README.md) | 0.1.0 | Plan conditional completion and stale recovery for individual job attempts | @ever-co/errors@workspace:^ |
| [@ever-co/job-dead-letters](packages/job-dead-letters/README.md) | 0.1.0 | Plan replay and discard records for failed jobs without rewriting their identity | @ever-co/errors@workspace:^ |
| [@ever-co/json-list-budget](packages/json-list-budget/README.md) | 0.1.0 | Select the largest prefix or suffix that fits a compact JSON array byte limit | @ever-co/errors@workspace:^ |
| [@ever-co/migration-ownership](packages/migration-ownership/README.md) | 0.1.0 | Explicit migration ownership, shared table claims and applied history checks | @ever-co/errors@workspace:^, @ever-co/mutation-budget@workspace:^ |
| [@ever-co/money](packages/money/README.md) | 0.1.2 | Exact decimal arithmetic, currency precision, rounding and allocation | @ever-co/errors@workspace:^ |
| [@ever-co/mutation-budget](packages/mutation-budget/README.md) | 0.1.0 | Per-operation row budgets with atomic reservations, equal splits and plan checks | @ever-co/errors@workspace:^ |
| [@ever-co/number-series](packages/number-series/README.md) | 0.1.0 | Plan numbered allocations, advances and UTC period resets | @ever-co/errors@workspace:^ |
| [@ever-co/order-lifecycle](packages/order-lifecycle/README.md) | 0.2.0 | Exact payment and fulfillment statuses, guarded order transitions and timestamp selection | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/otp](packages/otp/README.md) | 0.1.0 | Portable authenticator verification, enrollment and single-use recovery code helpers | @ever-co/errors@workspace:^ |
| [@ever-co/outbound-guard](packages/outbound-guard/README.md) | 0.1.0 | Public outbound URL policy with injected address resolution | None |
| [@ever-co/outbox-heads](packages/outbox-heads/README.md) | 0.1.0 | Select due outbox entries in partition order without bypassing a waiting head | @ever-co/errors@workspace:^ |
| [@ever-co/pagination](packages/pagination/README.md) | 0.1.0 | Opaque row and timestamp cursors with portable sort fingerprints and bounded page sizes | @ever-co/errors@workspace:^ |
| [@ever-co/payment-collection](packages/payment-collection/README.md) | 0.1.0 | Exact payment collection limits and status updates | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/pick-list](packages/pick-list/README.md) | 0.1.0 | Decide pick list transitions and count picked, short and pending lines | @ever-co/errors@workspace:^, @ever-co/pick-wave@workspace:^ |
| [@ever-co/pick-wave](packages/pick-wave/README.md) | 0.1.0 | Decide pick wave transitions from list and line facts and count the rows that block a move | @ever-co/errors@workspace:^ |
| [@ever-co/price-resolver](packages/price-resolver/README.md) | 0.1.0 | Price candidate eligibility, derivation, tie-break and resolution reporting | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/proration](packages/proration/README.md) | 0.1.0 | Balanced credits and charges for a change partway through a billing period | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/quantity](packages/quantity/README.md) | 0.1.1 | Exact unsigned base units and deterministic stock holds, releases and consumption | @ever-co/errors@workspace:^ |
| [@ever-co/query](packages/query/README.md) | 0.2.0 | Schema-driven query parsing, pagination, field selection and scoped resolvers | @ever-co/errors@workspace:^, @ever-co/pagination@workspace:^ |
| [@ever-co/reaction-summary](packages/reaction-summary/README.md) | 0.1.0 | Group reactions by record and emoji with one row per actor in first-use order | @ever-co/errors@workspace:^ |
| [@ever-co/receipt-value](packages/receipt-value/README.md) | 0.1.0 | Allocate a posted value across partial receipts by cumulative quantity | @ever-co/errors@workspace:^ |
| [@ever-co/recurrence](packages/recurrence/README.md) | 0.2.0 | Calendar-day recurrence rules, bounded previews and accounting periods | None |
| [@ever-co/redaction](packages/redaction/README.md) | 0.1.0 | Privacy filters for structured records, error messages and delivery logs | None |
| [@ever-co/regex-safety](packages/regex-safety/README.md) | 0.1.0 | Structural checks and stable verdicts for bounded, whole-value JavaScript patterns | None |
| [@ever-co/retry-delay](packages/retry-delay/README.md) | 0.1.0 | Calculate retry delays from an attempt budget, delay steps and optional jitter | @ever-co/errors@workspace:^ |
| [@ever-co/return-receipts](packages/return-receipts/README.md) | 0.1.0 | Plan exact return receipts and outstanding quantities across all requested lines | @ever-co/errors@workspace:^ |
| [@ever-co/rules](packages/rules/README.md) | 0.1.0 | Scoped business rules, exact decimal comparisons and ordered evaluation traces | @ever-co/money@workspace:^, @ever-co/regex-safety@workspace:^ |
| [@ever-co/schedule](packages/schedule/README.md) | 0.1.0 | Five-field cron, wall-clock scheduling and a host recurrence adapter | @ever-co/errors@workspace:^ |
| [@ever-co/slug](packages/slug/README.md) | 0.1.0 | Explicit slug normalization profiles, strict validation, truncation and stable labels | @ever-co/errors@workspace:^ |
| [@ever-co/stock-holds](packages/stock-holds/README.md) | 0.2.0 | Check stock holds and apply exact changes to reserved quantities | @ever-co/errors@workspace:^ |
| [@ever-co/stock-layers](packages/stock-layers/README.md) | 0.1.0 | Plan exact stock quantities across ordered open layers | @ever-co/errors@workspace:^ |
| [@ever-co/tax-basis](packages/tax-basis/README.md) | 0.2.0 | Exact per-unit, net and compound tax calculations for ordered parts | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/travel-estimate](packages/travel-estimate/README.md) | 0.1.0 | Estimate bounded travel time from distance, speed and a route multiplier | None |
| [@ever-co/unit-conversion](packages/unit-conversion/README.md) | 0.1.0 | Convert signed decimal quantities between units with exact factors and target rounding | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/webhook-signature](packages/webhook-signature/README.md) | 0.1.0 | Timestamped webhook signatures with raw byte verification and rotating secrets | @ever-co/errors@workspace:^ |

## Rust crates

| Crate | Version | Description | Runtime dependencies |
| --- | --- | --- | --- |
| [ever-app-capability](crates/app-capability/README.md) | 0.1.0 | What a target offers for web apps, and whether an app can run there | ever-app-spec@^0.9.0, serde@^1, serde_json@^1 |
| [ever-app-package](crates/app-package/README.md) | 0.3.1 | Reproducible packages of web apps with strict archives and sorted JSON | ryu-js@^1.0.4, serde@^1, serde_json@^1, sha2@^0.11.3, unicode-normalization@=0.1.25 |
| [ever-app-policy](crates/app-policy/README.md) | 0.2.1 | The signed document from which a gateway decides who may open which web app | ever-app-package@^0.3.1, ever-app-route@^0.5.1, serde@^1, serde_json@^1, sha2@^0.11.3 |
| [ever-app-route](crates/app-route/README.md) | 0.5.1 | Request decisions for a gateway in front of web apps | None |
| [ever-app-spec](crates/app-spec/README.md) | 0.9.0 | Format, checks and stable issues of the document that describes a web app | ever-app-route@^0.5.0, regex@^1.13.2, serde@^1, serde_json@^1, sha2@^0.11.3 |
| [ever-bin-capacity](crates/bin-capacity/README.md) | 0.1.0 | Compare a signed storage request with a bin limit and report the exact remaining capacity | num-bigint@^0.5.1, serde@^1 |
| [ever-bulk](crates/bulk/README.md) | 0.1.0 | Plan ordered bulk operations and identify invalid items before execution | serde@^1, serde_json@^1 |
| [ever-cart-totals](crates/cart-totals/README.md) | 0.1.0 | Exact cart totals and order balances from priced lines, tax, shipping and settled payments | ever-money@^0.1.2, serde@^1 |
| [ever-catalog-publication](crates/catalog-publication/README.md) | 0.1.0 | Channel publication history and product and variant visibility rules | None |
| [ever-concurrency](crates/concurrency/README.md) | 0.1.0 | Safe version checks and ordered conditional write predicates | ever-errors@^0.1.0 |
| [ever-content-screening](crates/content-screening/README.md) | 0.1.0 | Decide whether user content may be shown from the scores of any checker | serde@^1, serde_json@^1 |
| [ever-coupon-eligibility](crates/coupon-eligibility/README.md) | 0.1.0 | Check coupon windows and usage limits before redemption | serde@^1 |
| [ever-crypto-envelope](crates/crypto-envelope/README.md) | 0.1.0 | Authenticated AES-256-GCM storage envelopes with explicit wire formats | aes-gcm@^0.11.1, base64@^0.23.1 |
| [ever-errors](crates/errors/README.md) | 0.1.0 | Stable domain error codes and scalar JSON details | serde@^1 |
| [ever-formula](crates/formula/README.md) | 0.1.0 | Typed expressions, exact arithmetic and deterministic form conditions | ever-money@^0.1.2, ever-rules@^0.1.0, ryu-js@^1.0.4, serde@^1, serde_json@^1, time@^0.3.55 |
| [ever-geo-distance](crates/geo-distance/README.md) | 0.1.0 | Validated geographic points, spherical distances and inclusive radius checks in millimetres | serde@^1 |
| [ever-idempotency](crates/idempotency/README.md) | 0.1.0 | Retry decisions, canonical request fingerprints and bounded response snapshots | ryu-js@^1.0.4, serde_json@^1, sha2@^0.11.3, time@^0.3.55, url@^2.5.9 |
| [ever-ids](crates/ids/README.md) | 0.1.0 | Sortable identifiers and UUIDv4 from caller-supplied time and entropy | None |
| [ever-invoice-settlement](crates/invoice-settlement/README.md) | 0.1.0 | Exact invoice balances, overpayments and payment amount validation | ever-money@^0.1.2, serde@^1 |
| [ever-job-attempts](crates/job-attempts/README.md) | 0.1.0 | Plan conditional completion and stale recovery for individual job attempts | None |
| [ever-job-dead-letters](crates/job-dead-letters/README.md) | 0.1.0 | Plan replay and discard records for failed jobs without rewriting their identity | None |
| [ever-json-list-budget](crates/json-list-budget/README.md) | 0.1.0 | Select the largest prefix or suffix that fits a compact JSON array byte limit | None |
| [ever-migration-ownership](crates/migration-ownership/README.md) | 0.1.0 | Migration and table ownership derived from release descriptors | ever-errors@^0.1.0, ever-mutation-budget@^0.1.0 |
| [ever-money](crates/money/README.md) | 0.1.2 | Exact decimal amounts, currency precision, rounding and allocation | ever-errors@^0.1.0, num-bigint@^0.5.1 |
| [ever-mutation-budget](crates/mutation-budget/README.md) | 0.1.0 | Declared mutation budgets a call can consume, reporting the exhaustion | ever-errors@^0.1.0 |
| [ever-number-series](crates/number-series/README.md) | 0.1.0 | Plan numbered allocations, advances and UTC period resets | serde@^1, time@^0.3.55 |
| [ever-order-lifecycle](crates/order-lifecycle/README.md) | 0.2.0 | Exact payment and fulfillment statuses, guarded order transitions and timestamp selection | ever-money@^0.1.2, serde@^1 |
| [ever-otp](crates/otp/README.md) | 0.1.0 | Portable authenticator verification, enrollment and single-use recovery code helpers | ctutils@^0.4.9, data-encoding@^2.11.1, hmac@^0.13.0, sha1@^0.11.0, sha2@^0.11.3, zeroize@^1.9.2 |
| [ever-outbound-guard](crates/outbound-guard/README.md) | 0.1.0 | Public outbound URL policy with injected address resolution | url@^2.5.9 |
| [ever-outbox-heads](crates/outbox-heads/README.md) | 0.1.0 | Select due outbox entries in partition order without bypassing a waiting head | None |
| [ever-pagination](crates/pagination/README.md) | 0.1.0 | Opaque sorted row and database timestamp positions | base64@^0.23.1, serde@^1, serde_json@^1 |
| [ever-payment-collection](crates/payment-collection/README.md) | 0.1.0 | Exact payment collection limits and status updates | ever-money@^0.1.2, serde@^1 |
| [ever-pick-list](crates/pick-list/README.md) | 0.1.0 | Decide pick list transitions and count picked, short and pending lines | ever-pick-wave@^0.1.0, serde@^1 |
| [ever-pick-wave](crates/pick-wave/README.md) | 0.1.0 | Decide pick wave transitions from list and line facts and count the rows that block a move | serde@^1 |
| [ever-price-resolver](crates/price-resolver/README.md) | 0.1.0 | Exact price selection, list derivation, eligibility and tax preference rules | ever-money@^0.1.2, icu_collator@^2.4.1, icu_locale_core@^2.4.0, serde@^1, serde_json@^1, time@^0.3.55 |
| [ever-proration](crates/proration/README.md) | 0.1.0 | Balanced credits and charges for a change partway through a billing period | ever-money@^0.1.2, serde@^1 |
| [ever-quantity](crates/quantity/README.md) | 0.1.1 | Exact base units and checked stock changes | None |
| [ever-query](crates/query/README.md) | 0.2.0 | Typed query parsing, pagination, field selection and scoped resolvers | base64@^0.23.1, ever-pagination@^0.1.0, ryu-js@^1.0.4, serde@^1, serde_json@^1, time@^0.3.55 |
| [ever-reaction-summary](crates/reaction-summary/README.md) | 0.1.0 | Group reactions by record and emoji with one row per actor in first-use order | None |
| [ever-receipt-value](crates/receipt-value/README.md) | 0.1.0 | Allocate a posted value across partial receipts by cumulative quantity | num-bigint@^0.5.1, serde@^1 |
| [ever-recurrence](crates/recurrence/README.md) | 0.2.0 | Anchored civil recurrence rules and accounting periods | serde@^1, time@^0.3.55 |
| [ever-redaction](crates/redaction/README.md) | 0.1.0 | Local masking for JSON records, diagnostic messages and URL metadata | regex@^1.13.2, serde_json@^1, unicode-normalization@=0.1.25 |
| [ever-regex-safety](crates/regex-safety/README.md) | 0.1.0 | Structural checks for bounded JavaScript whole-value patterns | oxc_allocator@=0.163.0, oxc_regular_expression@=0.163.0 |
| [ever-retry-delay](crates/retry-delay/README.md) | 0.1.0 | Calculate retry delays from an attempt budget, delay steps and optional jitter | None |
| [ever-return-receipts](crates/return-receipts/README.md) | 0.1.0 | Plan exact return receipts and outstanding quantities across all requested lines | serde@^1 |
| [ever-rules](crates/rules/README.md) | 0.1.0 | Scoped rule validation, exact comparisons and complete evaluation traces | ever-money@^0.1.2, ever-regex-safety@^0.1.0, ryu-js@^1.0.4, serde@^1, serde_json@^1, time@^0.3.55 |
| [ever-schedule](crates/schedule/README.md) | 0.1.0 | Five-field cron, wall-clock scheduling and a host recurrence interface | jiff-tzdb@=1.0.0, jiff@^1.1.1 |
| [ever-slug](crates/slug/README.md) | 0.1.0 | Explicit slug normalization, validation and stable labels | unicode-normalization@=0.1.25 |
| [ever-stock-holds](crates/stock-holds/README.md) | 0.2.0 | Check stock holds and apply exact changes to reserved quantities | serde@^1 |
| [ever-stock-layers](crates/stock-layers/README.md) | 0.1.0 | Plan exact stock quantities across ordered open layers | serde@^1 |
| [ever-tax-basis](crates/tax-basis/README.md) | 0.2.0 | Exact per-unit, net and compound tax calculations for ordered parts | ever-money@^0.1.2, num-bigint@^0.5.1, serde@^1 |
| [ever-travel-estimate](crates/travel-estimate/README.md) | 0.1.0 | Estimate bounded travel time from distance, speed and a route multiplier | None |
| [ever-unit-conversion](crates/unit-conversion/README.md) | 0.1.0 | Convert signed decimal quantities between units with exact factors and target rounding | ever-money@^0.1.2 |
| [ever-webhook-signature](crates/webhook-signature/README.md) | 0.1.0 | Timestamped webhook signatures with raw byte verification and rotating secrets | hmac@^0.13.0, sha2@^0.11.3 |
