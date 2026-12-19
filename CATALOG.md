# Package Catalog

| Package | Version | Description | Runtime dependencies |
| --- | --- | --- | --- |
| [@ever-co/advisory-lock](packages/advisory-lock/README.md) | 0.1.0 | Advisory-lock key derivation and key-space registry for one shared PostgreSQL database | @ever-co/errors@workspace:^ |
| [@ever-co/app-capability](packages/app-capability/README.md) | 0.1.0 | What a target offers for web apps, and whether an app can run there | @ever-co/app-spec@workspace:^ |
| [@ever-co/app-package](packages/app-package/README.md) | 0.3.1 | Reproducible packages of web apps with strict archives and sorted JSON | None |
| [@ever-co/app-policy](packages/app-policy/README.md) | 0.2.1 | The signed document from which a gateway decides who may open which web app | @ever-co/app-package@workspace:^, @ever-co/app-route@workspace:^ |
| [@ever-co/app-route](packages/app-route/README.md) | 0.5.1 | Request decisions for a gateway in front of web apps | None |
| [@ever-co/app-spec](packages/app-spec/README.md) | 0.8.0 | Format, checks and stable issues of the document that describes a web app | @ever-co/app-route@workspace:^ |
| [@ever-co/concurrency](packages/concurrency/README.md) | 0.1.0 | Version preconditions and conditional write outcomes with numeric entity tags | @ever-co/errors@workspace:^ |
| [@ever-co/crypto-envelope](packages/crypto-envelope/README.md) | 0.1.0 | Authenticated AES-256-GCM storage envelopes with explicit wire formats | @ever-co/errors@workspace:^ |
| [@ever-co/errors](packages/errors/README.md) | 0.1.0 | Typed domain failures with stable codes and portable diagnostic data | None |
| [@ever-co/formula](packages/formula/README.md) | 0.1.0 | Typed formulas with exact decimals, bounded evaluation and extensible functions | @ever-co/regex-safety@workspace:^, @ever-co/rules@workspace:^ |
| [@ever-co/idempotency](packages/idempotency/README.md) | 0.1.0 | Retry plans, request fingerprints and bounded response snapshots | @ever-co/errors@workspace:^ |
| [@ever-co/ids](packages/ids/README.md) | 0.1.0 | Sortable identifiers and UUIDv4 from caller-supplied time and entropy | @ever-co/errors@workspace:^ |
| [@ever-co/money](packages/money/README.md) | 0.1.2 | Exact decimal arithmetic, currency precision, rounding and allocation | @ever-co/errors@workspace:^ |
| [@ever-co/otp](packages/otp/README.md) | 0.1.0 | Portable authenticator verification, enrollment and single-use recovery code helpers | @ever-co/errors@workspace:^ |
| [@ever-co/outbound-guard](packages/outbound-guard/README.md) | 0.1.0 | Public outbound URL policy with injected address resolution | None |
| [@ever-co/pagination](packages/pagination/README.md) | 0.1.0 | Opaque row and timestamp cursors with portable sort fingerprints and bounded page sizes | @ever-co/errors@workspace:^ |
| [@ever-co/price-resolver](packages/price-resolver/README.md) | 0.1.0 | Price candidate eligibility, derivation, tie-break and resolution reporting | @ever-co/errors@workspace:^, @ever-co/money@workspace:^ |
| [@ever-co/quantity](packages/quantity/README.md) | 0.2.0 | Exact base units, exact integer arithmetic and deterministic stock holds, releases and consumption | @ever-co/errors@workspace:^ |
| [@ever-co/query](packages/query/README.md) | 0.1.0 | Schema-driven query parsing, pagination, field selection and scoped resolvers | @ever-co/errors@workspace:^, @ever-co/pagination@workspace:^ |
| [@ever-co/recurrence](packages/recurrence/README.md) | 0.1.0 | Calendar-day recurrence rules, bounded previews and accounting periods | None |
| [@ever-co/redaction](packages/redaction/README.md) | 0.1.0 | Privacy filters for structured records, error messages and delivery logs | None |
| [@ever-co/regex-safety](packages/regex-safety/README.md) | 0.1.0 | Structural checks and stable verdicts for bounded, whole-value JavaScript patterns | None |
| [@ever-co/rules](packages/rules/README.md) | 0.1.0 | Scoped business rules, exact decimal comparisons and ordered evaluation traces | @ever-co/money@workspace:^, @ever-co/regex-safety@workspace:^ |
| [@ever-co/schedule](packages/schedule/README.md) | 0.1.0 | Five-field cron, wall-clock scheduling and a host recurrence adapter | @ever-co/errors@workspace:^ |
| [@ever-co/slug](packages/slug/README.md) | 0.1.0 | Explicit slug normalization profiles, strict validation, truncation and stable labels | @ever-co/errors@workspace:^ |
| [@ever-co/webhook-signature](packages/webhook-signature/README.md) | 0.1.0 | Timestamped webhook signatures with raw byte verification and rotating secrets | @ever-co/errors@workspace:^ |

## Rust crates

| Crate | Version | Description | Runtime dependencies |
| --- | --- | --- | --- |
| [ever-advisory-lock](crates/advisory-lock/README.md) | 0.1.0 | Advisory-lock key derivation and key-space registry for one shared PostgreSQL database | ever-concurrency@^0.1.0, ever-errors@^0.1.0, serde_json@^1 |
| [ever-app-capability](crates/app-capability/README.md) | 0.1.0 | What a target offers for web apps, and whether an app can run there | ever-app-spec@^0.8.0, serde@^1, serde_json@^1 |
| [ever-app-package](crates/app-package/README.md) | 0.3.1 | Reproducible packages of web apps with strict archives and sorted JSON | ryu-js@^1.0.4, serde@^1, serde_json@^1, sha2@^0.11.3, unicode-normalization@=0.1.25 |
| [ever-app-policy](crates/app-policy/README.md) | 0.2.1 | The signed document from which a gateway decides who may open which web app | ever-app-package@^0.3.1, ever-app-route@^0.5.1, serde@^1, serde_json@^1, sha2@^0.11.3 |
| [ever-app-route](crates/app-route/README.md) | 0.5.1 | Request decisions for a gateway in front of web apps | None |
| [ever-app-spec](crates/app-spec/README.md) | 0.8.0 | Format, checks and stable issues of the document that describes a web app | ever-app-route@^0.5.0, regex@^1.13.2, serde@^1, serde_json@^1, sha2@^0.11.3 |
| [ever-concurrency](crates/concurrency/README.md) | 0.1.0 | Safe version checks and ordered conditional write predicates | ever-errors@^0.1.0 |
| [ever-crypto-envelope](crates/crypto-envelope/README.md) | 0.1.0 | Authenticated AES-256-GCM storage envelopes with explicit wire formats | aes-gcm@^0.11.1, base64@^0.23.1 |
| [ever-errors](crates/errors/README.md) | 0.1.0 | Stable domain error codes and scalar JSON details | serde@^1 |
| [ever-formula](crates/formula/README.md) | 0.1.0 | Typed expressions, exact arithmetic and deterministic form conditions | ever-money@^0.1.2, ever-rules@^0.1.0, ryu-js@^1.0.4, serde@^1, serde_json@^1, time@^0.3.55 |
| [ever-idempotency](crates/idempotency/README.md) | 0.1.0 | Retry decisions, canonical request fingerprints and bounded response snapshots | ryu-js@^1.0.4, serde_json@^1, sha2@^0.11.3, time@^0.3.55, url@^2.5.9 |
| [ever-ids](crates/ids/README.md) | 0.1.0 | Sortable identifiers and UUIDv4 from caller-supplied time and entropy | None |
| [ever-keys](crates/keys/README.md) | 0.1.0 | Ed25519 signing keys: seeds, kid derivation, strict signatures, JWK export and EdDSA compact JWS | base64@^0.23.1, ed25519-dalek@^3.0.0, serde_json@^1, sha2@^0.11.3 |
| [ever-lease](crates/lease/README.md) | 0.1.0 | Worker leases with fencing tokens a holder can prove are still valid | ever-advisory-lock@^0.1.0, ever-errors@^0.1.0, ever-schedule@^0.1.0 |
| [ever-migration-ownership](crates/migration-ownership/README.md) | 0.1.0 | Migration and table ownership derived from release descriptors | ever-errors@^0.1.0, ever-mutation-budget@^0.1.0 |
| [ever-money](crates/money/README.md) | 0.1.2 | Exact decimal amounts, currency precision, rounding and allocation | ever-errors@^0.1.0, num-bigint@^0.5.1 |
| [ever-mutation-budget](crates/mutation-budget/README.md) | 0.1.0 | Declared mutation budgets a call can consume, reporting the exhaustion | ever-errors@^0.1.0 |
| [ever-otp](crates/otp/README.md) | 0.1.0 | Portable authenticator verification, enrollment and single-use recovery code helpers | ctutils@^0.4.9, data-encoding@^2.11.1, hmac@^0.13.0, sha1@^0.11.0, sha2@^0.11.3, zeroize@^1.9.2 |
| [ever-outbound-guard](crates/outbound-guard/README.md) | 0.1.0 | Public outbound URL policy with injected address resolution | url@^2.5.9 |
| [ever-pagination](crates/pagination/README.md) | 0.1.0 | Opaque sorted row and database timestamp positions | base64@^0.23.1, serde@^1, serde_json@^1 |
| [ever-quantity](crates/quantity/README.md) | 0.2.0 | Exact base units, exact integer arithmetic and checked stock changes | None |
| [ever-query](crates/query/README.md) | 0.1.0 | Typed query parsing, pagination, field selection and scoped resolvers | ever-pagination@^0.1.0, ryu-js@^1.0.4, serde@^1, serde_json@^1, time@^0.3.55 |
| [ever-recurrence](crates/recurrence/README.md) | 0.1.0 | Anchored civil recurrence rules and accounting periods | serde@^1, time@^0.3.55 |
| [ever-redaction](crates/redaction/README.md) | 0.1.0 | Local masking for JSON records, diagnostic messages and URL metadata | regex@^1.13.2, serde_json@^1, unicode-normalization@=0.1.25 |
| [ever-regex-safety](crates/regex-safety/README.md) | 0.1.0 | Structural checks for bounded JavaScript whole-value patterns | oxc_allocator@=0.163.0, oxc_regular_expression@=0.163.0 |
| [ever-rules](crates/rules/README.md) | 0.1.0 | Scoped rule validation, exact comparisons and complete evaluation traces | ever-money@^0.1.2, ever-regex-safety@^0.1.0, ryu-js@^1.0.4, serde@^1, serde_json@^1, time@^0.3.55 |
| [ever-schedule](crates/schedule/README.md) | 0.1.0 | Five-field cron, wall-clock scheduling and a host recurrence interface | jiff-tzdb@=1.0.0, jiff@^1.1.1 |
| [ever-slug](crates/slug/README.md) | 0.1.0 | Explicit slug normalization, validation and stable labels | unicode-normalization@=0.1.25 |
| [ever-webhook-signature](crates/webhook-signature/README.md) | 0.1.0 | Timestamped webhook signatures with raw byte verification and rotating secrets | hmac@^0.13.0, sha2@^0.11.3 |
| [ever-webhooks](crates/webhooks/README.md) | 0.1.0 | Webhook endpoint URL policy: registration and delivery shape, loopback door, header lookup | ever-outbound-guard@^0.1.0, url@^2.5.9 |

## Rust crates without a TypeScript twin

| Crate | Why the twin is not here yet |
| --- | --- |
| [ever-keys](crates/keys/README.md) | Rust-only this wave: no product verifies a compact JWS in TypeScript yet. @ever-co/keys lands, replaying spec/keys/vectors/keys.json, when one does. |
| [ever-webhooks](crates/webhooks/README.md) | Rust-only this wave: no product registers or delivers webhooks in TypeScript yet. @ever-co/webhooks lands, replaying spec/webhooks/vectors/targets.json, when one does. |
