# Changelog

All notable changes to this package are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/); this package uses semantic versioning.

## Unreleased

### Added

- Window comparisons retain up to nine fractional digits. Empty windows and reversed quantity bands
  have no overlap. Identifier ties use English collation and then the original UTF-16 code units.

- `resolvePrice(request, ports)`: one subject, one currency, one instant. Eligibility with half-open
  windows and closed quantity bands, derivation of a `PERCENT_OFF` row from a base the host supplies or
  from another price list (at most five deep, a cycle refused), the tie-break total order with an
  `OVERRIDE` list winning outright and two of them at one priority refused, the `originalAmount` rule,
  the tax-basis precedence and the margin guard as a notice.
- The interval tests a resolution is built from, exported because every pricing module re-implements
  them: `windowContains`, `periodsOverlap`, `tierOverlaps`, `tierContains`, `canonicalInstant`,
  `instantMillis`.
- `minimumPriceForMargin(cost, minMarginPercent, currency)`, the margin floor `cost ÷ (1 − margin)`.
- The ports a host fills: `PriceBasePort`, `PriceRulesPort`, `PriceTaxPreferencePort`.
- `PriceResolverError` with the codes the specification names, and the shared vectors in
  `spec/price-resolver/vectors` that any implementation can replay.
