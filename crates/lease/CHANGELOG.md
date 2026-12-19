# Changelog

## 0.1.0

Initial release. Hold one background job for one worker with a fencing token the holder can prove before it writes: a
grant always raises the fence by one even for the same holder, a renewal only extends the term, and a proof is checked
fence, then holder, then term, so a displaced worker's replay is refused as `LEASE_SUPERSEDED` naming the current holder
and fence instead of being trusted. Terms run from 1000 to 3600000 milliseconds (`LEASE_TERM_INVALID` outside them), a
holder outside 64 bytes is `LEASE_HOLDER_INVALID`, a job that is not a registered lock domain is
`LEASE_JOB_UNREGISTERED`, and `hold_lease` renews while the work runs and stops the moment a proof fails. The crate owns
no table, no driver and no lock statement: `LeaseHost` and `LeaseSession` are implemented by the product.
