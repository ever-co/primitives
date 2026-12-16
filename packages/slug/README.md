# @ever-co/slug

Choose a normalization profile for a new label or preserve an existing spelling. Validation checks the original input. It never silently rewrites a stored address.

```ts
import { slugify, slugViolation, truncateSlug, slugHash } from '@ever-co/slug';

const name = 'Café & Crème Guide';
const base = truncateSlug(slugify(name, 'international'), 60);
const candidate = base || 'entry-' + slugHash(name);
const issue = slugViolation(candidate, { minLength: 2, maxLength: 60 });
// candidate is "cafe-creme-guide" and issue is null
```

All profiles may produce an empty string. A host decides whether to prompt, use a fallback or refuse it. A hash can collide. Enforce uniqueness at the storage boundary and keep random suffixes in the host.

Use `fold` only for compatibility with addresses that permit underscores and edge hyphens. The other profiles produce strict segments. See [the complete rules and examples](https://github.com/ever-co/primitives/tree/develop/spec/slug).
