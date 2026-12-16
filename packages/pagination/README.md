# @ever-co/pagination

Resume a stable list under the same sort, or carry a database timestamp without losing fractional digits. Use the same profile when issuing and reading a cursor.

```ts
import { CursorCodec, keysetLimit } from '@ever-co/pagination';

const order = [{ field: 'name', direction: 'ASC' }] as const;
const token = CursorCodec.encode('Amber', 'row-7', order);
const position = CursorCodec.decodeForSort(token, order);
const limit = keysetLimit(20);
```

For timestamp and UUID lists use `encodeKeysetCursor({ updatedAt, id })` and `decodeKeysetCursor(token)`. Supply the database timestamp as text. Use a stable order with the row ID as the final key. A cursor is readable client data. Scope and authorize each query independently. Readers reject malformed or noncanonical payloads. Sorted rows without a historical fingerprint remain readable.
