# @ever-co/query

Parse a request once and pass the resulting tree to the storage adapter. Use the same schema for every transport.

```ts
import { toApiQuery, toSkip } from '@ever-co/query';

const query = toApiQuery({
  filter: { price: { gte: '12.30' } },
  sort: '-price',
  page: { number: 2, limit: 10 }
}, {
  resource: 'item',
  filterable: ['price'], kinds: { price: 'DECIMAL' },
  sortable: ['price'], selectable: ['id', 'price'], expandable: []
});

toSkip(query); // 10
```

## Host responsibilities

Call `validateQueryStringLength` on the raw URL query before decoding. Bound the size of request bodies and decoded values. Supply explicit lists for externally reachable fields. Omitted lists preserve permissive parsing. An empty list denies all static paths for that operation. Pass resource, locale and scope from trusted host metadata. Authorize every read, including deleted rows, before running a query or projecting records.

Use a separate `DynamicQueryFields` instance for each scope and expose it as `schema.dynamicFields`. A resolver is synchronous and trusted. Keep it alive until translation finishes. Call the release function when done. A newer registration survives a repeated release.

Map stable `ApiQueryError` codes to transport errors. Keep diagnostics private. Check whether the caller may see the optional `allowed` list before exposing it. Use `@ever-co/errors` for scalar error details and `@ever-co/pagination` for keyset cursors.

### Upgrading from 0.1

`isApiQueryError` checks the constructor from the loaded module. If a list adapter still depends on 0.1, handle its errors with that copy's guard at the adapter boundary. Use the 0.2 guard for the new connection calls. Loading different versions or separate module instances can give you distinct constructors. Rethrow unrecognized errors. A matching name or code alone does not establish the error type.

Add `PAGINATION_CURSOR_INVALID`, `PAGINATION_DIRECTION_CONFLICT`, `PAGINATION_ANCHOR_REQUIRED` and `PAGINATION_STYLE_CONFLICT` to exhaustive error switches.

## Return an offset connection

Resolve the requested slice before reading the store. A zero width means the page is empty. Some drivers interpret a zero limit as unlimited, so skip the row fetch in that case.

```ts
import { connectionFromOffsetPage, resolveConnectionWindow } from '@ever-co/query';

const rows = ['amber', 'blue', 'green'];
const { skip, take } = resolveConnectionWindow({ first: 2, after: 'MA==' });
const items = rows.slice(skip, skip + take);
const page = connectionFromOffsetPage({ items, total: rows.length }, skip, take);
// page.nodes is ['blue', 'green'] and page.pageInfo.hasNextPage is false.
```

Authorize and scope the rows and the total together. Use a stable order with a unique tie breaker. Inserts and removals can shift offsets between requests. Keep these positional cursors separate from keyset cursors.

See the [shared contract](../../spec/query/README.md) for wire formats, projection semantics and limits.
