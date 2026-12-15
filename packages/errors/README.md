# @ever-co/errors

Use stable codes to distinguish business failures without importing a transport framework. Only include safe diagnostics. The serializer omits the stack.

```ts
import { DomainError } from '@ever-co/errors';

throw new DomainError('HOLD_EXPIRED', 'Reserve stock again', { retryable: true });
```

Check live exceptions with `isDomainError`. A wire object is data and must be validated before use.
