# @ever-co/regex-safety

Inspect whole-value patterns before storing them. A caller can use the same structural checks in a browser and on a server. An unsuccessful verdict contains a stable reason and a short explanation. Only an accepted verdict contains a source string.

```ts
import { RULE_MAX_MATCH_INPUT, sanitizeRegExp } from '@ever-co/regex-safety';

const options = { caseInsensitive: false };
const verdict = sanitizeRegExp('[A-Z]{2}', options);
const input = 'AB';
const matches = verdict.source !== undefined &&
  input.length <= RULE_MAX_MATCH_INPUT &&
  new RegExp(verdict.source, options.caseInsensitive ? 'i' : '').test(input);
```

Check the subject length before running a match. Keep the case flag used during inspection and compile only the returned source. The default assumes case-insensitive matching. These structural checks are conservative and do not provide an execution deadline or a guarantee about engine behavior. Enforce host resource limits independently.

[Policy and portable cases](https://github.com/ever-co/primitives/tree/develop/spec/regex-safety)
