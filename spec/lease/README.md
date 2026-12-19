# Worker leases and fencing tokens

One background job in a shared database has one holder at a time, and a holder must be able to prove its token is still current before it writes. A late worker that finished old work must be refused by the row it reads, not by good intentions.

## Terms

1. A term is 1000 to 3600000 milliseconds. Outside it is `LEASE_TERM_INVALID`. The maximum is deliberately one hour: a job that may outlive its term renews, so a crash leaves a bounded window in which nobody does the work.
2. An identity is 1 to 64 bytes, else `LEASE_HOLDER_INVALID`. An instant or expiry that is not positive is `LEASE_INSTANT_INVALID`. A fence outside the published bound is `LEASE_FENCE_INVALID`. A row read for a different key is `LEASE_RESOURCE_MISMATCH`. A job that is not a registered lock domain is `LEASE_JOB_UNREGISTERED`, because its key comes from `spec/advisory-lock/registry.json` and not from the caller.

## Taking a lease

Take the advisory lock first, then read the row, then write. `pg_try_advisory_lock` answers `false` without waiting, which is what keeps a crowd of workers from queueing on one job. A grant always raises the fence by one, even for the same holder, so a token is never reusable after a reacquisition. A renewal never moves the fence: it only extends the term.

## Proof

A proof is checked in this order, and the first failure is the answer:

1. Fence. A token below the current row's fence is `LEASE_SUPERSEDED`, and the refusal names the current holder and the current fence. This is what a displaced worker's replay produces.
2. Holder. A token presented by an identity that does not own the row is `LEASE_HOLDER_MISMATCH`.
3. Term. A row nobody renewed in time is `LEASE_EXPIRED`, reporting the expiry and the instant that proved it. A lapsed lease cannot be rescued by renewing it after the fact.
4. Otherwise `LEASE_VALID`, carrying the accepted fence and the expiry.

Details carry only finite numbers: the expiry and the check instant. A denial converts to the shared error envelope with the code above.

## Holding

`hold_lease` runs the whole cycle: acquire, read, claim at the next fence, then renew while the work runs. It stops the moment a proof fails and reports `Held`, `Busy` or `Host` when no lease was issued. A holder that loses the lease mid-work cannot write after the resume, and the release it attempts afterwards changes nothing.

## Host duties

The crate owns no table and no driver. `LeaseHost` takes the advisory lock and `LeaseSession` reads, claims and releases the lease row for one key. The product chooses the table, keeps the row, and releases the advisory lock or retires its connection on every exit, including cancellation. One scheduled occurrence is one member name, so two workers racing on the same slot derive the same key and a late worker derives the next slot, never the one it missed.

## TypeScript twin

No TypeScript twin here, deliberately. The crate owns no table, no driver and no lock statement, the product implements
`LeaseHost` and `LeaseSession` on its own connection, and the part a NestJS worker must agree on with the Rust side — the
key derived from `spec/advisory-lock/registry.json` — is already published as `@ever-co/advisory-lock`. No published
vectors either, because there is no second implementation to replay them against yet.

Decision 2026-12-19: the authority for the TypeScript half is `@ever-co/advisory-lock`, cited at
`packages/advisory-lock/src/index.ts:309`, where `deriveKey` turns a domain and member into the key both sides lock on.

Codes: `LEASE_HOLDER_INVALID`, `LEASE_TERM_INVALID`, `LEASE_INSTANT_INVALID`, `LEASE_FENCE_INVALID`, `LEASE_RESOURCE_MISMATCH`, `LEASE_JOB_UNREGISTERED`, `LEASE_HOST_FAILED`, `LEASE_VALID`, `LEASE_SUPERSEDED`, `LEASE_EXPIRED`, `LEASE_HOLDER_MISMATCH`.
