# Whole-value pattern checks

The input is a JavaScript pattern and a case policy. Limits count UTF-16 code units. The default screen accepts at most 256 units, and a caller must restrict the subject to 512 before matching. The lower-level analyzer takes a length limit and a required case flag. Validate those settings as trusted configuration.

## Results

`isSafePattern` returns the decision. `describePattern` adds a stable reason and a diagnostic on rejection. `sanitizeRegExp` returns the same verdict, with a fully anchored source only when accepted. A structural check can reject valid syntax. Consumers must base decisions on the reason code, since diagnostic text may change.

The syntax step uses the current JavaScript engine. The structural pass bounds parse depth, groups, paths, alternatives and repetition. It checks ambiguity, nullable loops, lookarounds and overlap. No caller-supplied expression runs during inspection. Match only whole values with the declared case flag. Engines without support for newer JavaScript syntax may return a syntax error before the structural check.

Rust uses a pinned ECMAScript grammar parser. Before recursive syntax validation it checks the anchored source for balanced delimiters and the nesting limit. Inputs with both excessive depth and invalid syntax may report complexity first. The Rust analyzer accepts stricter caller limits and always enforces the 256-unit ceiling. For cross-runtime decisions use a common limit of at most 256 and the same case flag.

## Verification

Each row in [patterns.json](vectors/patterns.json) contains the pattern, the case-insensitive flag and the expected rejection code. A null code means acceptance. The suite covers each declared code, Unicode length boundaries, literal text, character classes and both case policies. Compare decisions using the same JavaScript grammar when qualifying another runtime.
