# @ever-co/redaction

Choose the filter for the data you have. All helpers operate locally. Pass plain data and enforce input limits at your logging boundary.

```ts
import { redactHeaders, redactBody, redactErrorText } from '@ever-co/redaction';

const record = {
  headers: redactHeaders({ Authorization: 'example' }, ['x-session']),
  body: redactBody({ item: 1, password: 'example' }),
  message: redactErrorText('Basic example'),
};
```

- `redactHeaders` matches names case-insensitively and accepts extra sensitive header names. `redactBody` masks sensitive fields and copies ordinary JSON objects and arrays. Both avoid evaluating getters on the records they copy.
- `redactString` masks exact literal occurrences, including overlaps. It ignores supplied strings shorter than four UTF-16 code units.
- `scanForSecrets`, `containsSecret` and `redactSecrets` apply the same recognition rules to text. A match contains a rule name, a normalized offset and a constant ellipsis in place of any sample.
- `redactSecretUrl` and `redactSecretValue` handle share links and request metadata. `redactErrorText` applies additional heuristics for diagnostics. `redactGenerationText` filters error, warning and log message fields while preserving identity for unchanged inputs.

Treat these as secondary safeguards. Prefer recording an allowlist of public fields. Pattern matching can miss sensitive data and mask ordinary words. Do not pass live objects or secrets to a log sink.

[Behavior and examples](https://github.com/ever-co/primitives/tree/develop/spec/redaction)
