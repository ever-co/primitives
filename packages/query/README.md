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

Catch `ApiQueryError` to map stable codes to transport errors. Keep diagnostics private. Check whether the caller may see the optional `allowed` list before exposing it. Use `@ever-co/pagination` for cursor encoding and `@ever-co/errors` for scalar error details.

See the [shared contract](../../spec/query/README.md) for wire formats, projection semantics and limits.
