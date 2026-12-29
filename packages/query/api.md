# API report

## dist/index.d.cts

```ts
import { DomainError } from "@ever-co/errors";
import { CursorCodec, CursorPayload } from "@ever-co/pagination";
/** Every operator the query protocol understands. */
export type FilterOperator = 'eq' | 'ne' | 'in' | 'nin' | 'like' | 'ilike' | 'gt' | 'gte' | 'lt' | 'lte' | 'between' | 'isNull' | 'contains';
export interface DynamicQueryFieldRef {
  readonly prefix: string;
  readonly key: string;
  /** The public name of the resource the field was resolved on. */
  readonly resource: string;
}
export type FilterNode = {
  readonly kind: 'condition';
  /** The path from the resource root, one or two segments. */
  readonly path: readonly string[];
  readonly op: FilterOperator;
  /** The value, already coerced to the field's kind. Never a bare `null` — see `isNull`. */
  readonly value: unknown;
  /** Set when the path names a dynamic field: the translator hands the condition to its resolver. */
  readonly dynamic?: DynamicQueryFieldRef;
} | {
  readonly kind: 'and';
  readonly children: readonly FilterNode[];
  readonly negated?: boolean;
} | {
  readonly kind: 'or';
  readonly children: readonly FilterNode[];
  readonly negated?: boolean;
};
/** One sort key: a field the resource allows sorting by, and the direction. */
export interface SortKey {
  readonly field: string;
  readonly direction: 'ASC' | 'DESC';
  /** Set when the field is a dynamic field: the translator hands the key to its resolver. */
  readonly dynamic?: DynamicQueryFieldRef;
}
export type PageRequest = {
  readonly mode: 'OFFSET';
  readonly number: number;
  readonly limit: number;
} | {
  readonly mode: 'CURSOR';
  readonly limit: number;
  readonly after?: string | undefined;
  readonly before?: string | undefined;
};
/** A sparse fieldset: the paths a caller asked for, in the order they asked for them. */
export interface FieldSelection {
  readonly paths: readonly string[];
}
/** The request-scoped overrides the protocol forwards without interpreting. */
export interface ApiQueryContext {
  readonly locale?: string;
  readonly currency?: string;
  readonly channelId?: string;
  readonly regionId?: string;
}
/** Everything a list route needs, in one object, after validation and normalisation. */
export interface ApiQuery {
  /** The public name: `role`, never a storage-qualified name. */
  readonly resource: string;
  readonly filter?: FilterNode | undefined;
  readonly sort: readonly SortKey[];
  readonly page: PageRequest;
  readonly fields?: FieldSelection | undefined;
  readonly expand: readonly string[];
  readonly q?: string | undefined;
  readonly withDeleted: boolean;
  readonly context: ApiQueryContext;
  /** True when the caller used the legacy single-JSON parameter, so the response can say so. */
  readonly legacy: boolean;
}
export declare const API_QUERY_LIMITS: {
  /** Segments in a filter path: `customer.name` is two, `customer.address.city` is not allowed. */
  readonly filterPathSegments: 2;
  /** How deep boolean groups may nest. */
  readonly filterNestingLevels: 2;
  /** Elements in one boolean group. */
  readonly filterGroupSize: 20;
  /** Keys in one filter object: the top level, and every boolean-group member. */
  readonly filterTopLevelKeys: 32;
  /** Values in one `in` / `nin` list. */
  readonly inListWidth: 200;
  readonly filterDisjunctions: 256;
  /** Sort keys in one request. */
  readonly sortKeys: 3;
  /** Paths in one `fields` selection. */
  readonly fieldPaths: 60;
  /** Segments in one `fields` path. */
  readonly fieldPathSegments: 2;
  /** Paths in one `expand` list. */
  readonly expandPaths: 5;
  /** Segments in one `expand` path. */
  readonly expandDepth: 3;
  /** Characters in the free-text parameter. */
  readonly searchLength: 128;
  /** Bytes of the whole query string. */
  readonly queryStringBytes: 8192;
  /** The highest one-based page number an offset page may ask for. */
  readonly maxPageNumber: 1000;
  /** Page size when the caller does not ask for one. */
  readonly defaultPageSize: 20;
  readonly legacyDefaultPageSize: 10;
  /** The largest page size any resource may be read with. */
  readonly maxPageSize: 100;
  /** Characters in one opaque cursor. A cursor is minted by this server and is never long. */
  readonly cursorLength: 512;
};
export type ApiQueryErrorCode = 'PAGINATION_DIRECTION_CONFLICT' | 'PAGINATION_ANCHOR_REQUIRED' | 'PAGINATION_STYLE_CONFLICT' | 'PAGINATION_CURSOR_INVALID' | 'VALIDATION_FAILED' | 'VALIDATION_INVALID_ENUM' | 'VALIDATION_INVALID_DATE_RANGE' | 'VALIDATION_MONEY_PRECISION' | 'VALIDATION_URI_TOO_LONG' | 'QUERY_UNKNOWN_FILTER_FIELD' | 'QUERY_UNSUPPORTED_OPERATOR' | 'QUERY_FILTER_DEPTH_EXCEEDED' | 'QUERY_NESTING_LIMIT_EXCEEDED' | 'QUERY_SORT_NOT_ALLOWED' | 'QUERY_FIELD_NOT_SELECTABLE' | 'QUERY_EXPAND_NOT_ALLOWED' | 'QUERY_EXPAND_DEPTH_EXCEEDED' | 'QUERY_PAGE_LIMIT_EXCEEDED' | 'QUERY_CURSOR_INVALID' | 'QUERY_CURSOR_SORT_MISMATCH';
export declare class ApiQueryError extends DomainError<ApiQueryErrorCode> {
  readonly allowed: readonly string[] | undefined;
  constructor(code: ApiQueryErrorCode, message: string, context?: Readonly<Record<string, unknown>>);
}
export declare function isApiQueryError(value: unknown): value is ApiQueryError;
export declare function validateQueryStringLength(rawQueryString?: string | null): void;
export declare function formatSortKeys(sort: readonly SortKey[] | undefined): string;
export declare function resolveDefaultPageSize(defaultPageSize?: number, maxPageSize?: number): number;
export declare function resolveMaxPageSize(maxPageSize?: number): number;
export interface ConnectionPageSelection {
  readonly first?: number | null;
  readonly after?: string | null;
  readonly last?: number | null;
  readonly before?: string | null;
  readonly limit?: number | null;
  readonly offset?: number | null;
}
export interface OffsetConnection<T> {
  readonly nodes: readonly T[];
  readonly edges: readonly {
    readonly node: T;
    readonly cursor: string;
  }[];
  readonly totalCount: number;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly hasPreviousPage: boolean;
    readonly startCursor: string | null;
    readonly endCursor: string | null;
  };
}
/** A zero-based row index encoded as standard, padded Base64. */
export declare function encodeOffsetCursor(offset: number): string;
/** Reject alternate encodings, including leading zeroes, omitted padding and unused bits. */
export declare function readCursorOffset(cursor: unknown): number;
/** Resolve an exclusive cursor or an offset before fetching a slice in display order. */
export declare function resolveConnectionWindow(selection?: ConnectionPageSelection | null): {
  skip: number;
  take: number;
};
/** Wrap an already sliced, authorized page. Supply the original width for short pages. */
export declare function connectionFromOffsetPage<T>(page?: {
  readonly items?: readonly T[];
  readonly total?: number;
} | null, skip?: number, take?: number): OffsetConnection<T>;
/** What a resolver answers about one of its fields on one resource. */
export interface DynamicQueryField {
  /** The value kind, which decides the operators a filter on the field accepts. */
  readonly kind: ApiQueryFieldKind;
  readonly filterable: boolean;
  readonly sortable: boolean;
}
export interface DynamicQueryFieldResolver {
  resolve(resource: string, key: string): DynamicQueryField | undefined;
}
/** A path a bound resolver answers: the field it names, and what the resolver says about it. */
export interface ResolvedDynamicQueryField {
  readonly ref: DynamicQueryFieldRef;
  readonly field: DynamicQueryField;
}
/** Create a separate registry for each independent host or request. */
export declare class DynamicQueryFields {
  #private;
  register(prefix: string, resolver: DynamicQueryFieldResolver): () => void;
  get(prefix: string): DynamicQueryFieldResolver | undefined;
}
export declare function isDynamicQueryFieldKey(key: string): boolean;
export declare function findDynamicQueryField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined;
export declare function findDynamicFilterField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined;
export declare function findDynamicSortField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined;
/** The value domain of a filterable field, as the resource's metadata declares it. */
export type ApiQueryFieldKind = 'ID' | 'STRING' | 'NUMBER' | 'DECIMAL' | 'BOOLEAN' | 'DATE' | 'ENUM' | 'JSON';
export interface ApiQuerySchema {
  /** The public name: `role`, never a storage-qualified name. */
  readonly resource: string;
  /** Fields a caller may filter on. A dotted entry is a one-level relation path. */
  readonly filterable?: readonly string[];
  /** Fields a caller may sort by. Sorting and filtering are independent allow-lists. */
  readonly sortable?: readonly string[];
  /** Paths a caller may ask for in a sparse fieldset. */
  readonly selectable?: readonly string[];
  /** Relations a caller may expand, as dotted paths. */
  readonly expandable?: readonly string[];
  /** Fields the free-text parameter searches. */
  readonly searchable?: readonly string[];
  /** The sort applied when a caller asks for none. Required for cursor pagination. */
  readonly defaultSort?: readonly string[];
  /** The kind of each filterable field, which decides the operators it accepts. */
  readonly kinds?: Readonly<Record<string, ApiQueryFieldKind>>;
  /** The page size used when a caller asks for none. Twenty when unset. */
  readonly defaultPageSize?: number;
  /** The largest page a caller may ask for. One hundred when unset, never above it. */
  readonly maxPageSize?: number;
  /** Set when counting the filtered set is an estimate rather than an exact count. */
  readonly totalIsApproximate?: boolean;
  /** The host supplies only the field resolvers visible in this scope. */
  readonly dynamicFields?: Pick<DynamicQueryFields, 'get'>;
}
/** Check host metadata before passing it to the parsers. Trust only host-provided resolvers. */
export declare function isApiQuerySchema(value: unknown): value is ApiQuerySchema;
/** The raw wire values a request carries, before any of them have been interpreted. */
export interface ApiQueryParams {
  /** Filter conditions: the nested object the query-string parser produced, or a JSON string. */
  readonly filter?: unknown;
  /** Sort keys: `-createdAt,name`, a list of tokens, or a list of `{ field, direction }`. */
  readonly sort?: unknown;
  /** The page: `{ number, limit, after, before }`, in any of the shapes the wire allows. */
  readonly page?: unknown;
  /** Sparse fieldset: `id,title,lines.sku`, a list, or an object with truthy leaves. */
  readonly fields?: unknown;
  /** Relation expansion: `customer,lines.variant`, or a list. */
  readonly expand?: unknown;
  /** Free text over the resource's declared searchable fields. */
  readonly q?: unknown;
  /** Whether soft-deleted rows are included. */
  readonly withDeleted?: unknown;
  /** The public name, when the caller knows it independently of the schema. */
  readonly resource?: string;
  /** Request-scoped overrides, forwarded rather than interpreted. */
  readonly context?: ApiQueryContext;
  /** Whether the values came from the legacy single-JSON parameter. */
  readonly legacy?: boolean;
}
export declare function parsePage(raw: unknown, schema?: ApiQuerySchema, sort?: readonly SortKey[]): PageRequest;
export declare function parseSearch(raw: unknown): string | undefined;
export declare function toApiQuery(params: ApiQueryParams, schema?: ApiQuerySchema): ApiQuery;
export declare function toSkip(query: ApiQuery): number;
export declare function pageNumberFromOffset(offset: unknown, limit: number): number;
export declare function parseSort(raw: unknown, schema?: ApiQuerySchema): SortKey[];
export declare function parseSortFromLegacyOrder(order: unknown, schema?: ApiQuerySchema): SortKey[];
export declare function resolveEffectiveSort(requested: readonly SortKey[], schema?: ApiQuerySchema): SortKey[];
export declare function parseFields(raw: unknown, schema?: ApiQuerySchema): FieldSelection | undefined;
export declare function flattenSelectObject(value: unknown): string[];
export declare function parseExpand(raw: unknown, schema?: ApiQuerySchema): string[];
/** Project own properties of authorized records and their to-many relations. */
export declare function applyProjection(rows: readonly Record<string, unknown>[], selection?: FieldSelection): readonly Record<string, unknown>[];
export declare const FILTER_OPERATORS_BY_KIND: Readonly<Record<ApiQueryFieldKind, readonly FilterOperator[]>>;
export declare const DEFAULT_FILTER_OPERATORS: readonly FilterOperator[];
/** The operators a field accepts, given its declared kind. */
export declare function operatorsForKind(kind: ApiQueryFieldKind | undefined): readonly FilterOperator[];
export declare function validateFilterLimits(raw: unknown, schema?: ApiQuerySchema): void;
export declare function parseFilter(raw: unknown, schema?: ApiQuerySchema): FilterNode | undefined;
export { CursorCodec, type CursorPayload };
```

## dist/index.d.ts

```ts
import { DomainError } from "@ever-co/errors";
import { CursorCodec, CursorPayload } from "@ever-co/pagination";
/** Every operator the query protocol understands. */
export type FilterOperator = 'eq' | 'ne' | 'in' | 'nin' | 'like' | 'ilike' | 'gt' | 'gte' | 'lt' | 'lte' | 'between' | 'isNull' | 'contains';
export interface DynamicQueryFieldRef {
  readonly prefix: string;
  readonly key: string;
  /** The public name of the resource the field was resolved on. */
  readonly resource: string;
}
export type FilterNode = {
  readonly kind: 'condition';
  /** The path from the resource root, one or two segments. */
  readonly path: readonly string[];
  readonly op: FilterOperator;
  /** The value, already coerced to the field's kind. Never a bare `null` — see `isNull`. */
  readonly value: unknown;
  /** Set when the path names a dynamic field: the translator hands the condition to its resolver. */
  readonly dynamic?: DynamicQueryFieldRef;
} | {
  readonly kind: 'and';
  readonly children: readonly FilterNode[];
  readonly negated?: boolean;
} | {
  readonly kind: 'or';
  readonly children: readonly FilterNode[];
  readonly negated?: boolean;
};
/** One sort key: a field the resource allows sorting by, and the direction. */
export interface SortKey {
  readonly field: string;
  readonly direction: 'ASC' | 'DESC';
  /** Set when the field is a dynamic field: the translator hands the key to its resolver. */
  readonly dynamic?: DynamicQueryFieldRef;
}
export type PageRequest = {
  readonly mode: 'OFFSET';
  readonly number: number;
  readonly limit: number;
} | {
  readonly mode: 'CURSOR';
  readonly limit: number;
  readonly after?: string | undefined;
  readonly before?: string | undefined;
};
/** A sparse fieldset: the paths a caller asked for, in the order they asked for them. */
export interface FieldSelection {
  readonly paths: readonly string[];
}
/** The request-scoped overrides the protocol forwards without interpreting. */
export interface ApiQueryContext {
  readonly locale?: string;
  readonly currency?: string;
  readonly channelId?: string;
  readonly regionId?: string;
}
/** Everything a list route needs, in one object, after validation and normalisation. */
export interface ApiQuery {
  /** The public name: `role`, never a storage-qualified name. */
  readonly resource: string;
  readonly filter?: FilterNode | undefined;
  readonly sort: readonly SortKey[];
  readonly page: PageRequest;
  readonly fields?: FieldSelection | undefined;
  readonly expand: readonly string[];
  readonly q?: string | undefined;
  readonly withDeleted: boolean;
  readonly context: ApiQueryContext;
  /** True when the caller used the legacy single-JSON parameter, so the response can say so. */
  readonly legacy: boolean;
}
export declare const API_QUERY_LIMITS: {
  /** Segments in a filter path: `customer.name` is two, `customer.address.city` is not allowed. */
  readonly filterPathSegments: 2;
  /** How deep boolean groups may nest. */
  readonly filterNestingLevels: 2;
  /** Elements in one boolean group. */
  readonly filterGroupSize: 20;
  /** Keys in one filter object: the top level, and every boolean-group member. */
  readonly filterTopLevelKeys: 32;
  /** Values in one `in` / `nin` list. */
  readonly inListWidth: 200;
  readonly filterDisjunctions: 256;
  /** Sort keys in one request. */
  readonly sortKeys: 3;
  /** Paths in one `fields` selection. */
  readonly fieldPaths: 60;
  /** Segments in one `fields` path. */
  readonly fieldPathSegments: 2;
  /** Paths in one `expand` list. */
  readonly expandPaths: 5;
  /** Segments in one `expand` path. */
  readonly expandDepth: 3;
  /** Characters in the free-text parameter. */
  readonly searchLength: 128;
  /** Bytes of the whole query string. */
  readonly queryStringBytes: 8192;
  /** The highest one-based page number an offset page may ask for. */
  readonly maxPageNumber: 1000;
  /** Page size when the caller does not ask for one. */
  readonly defaultPageSize: 20;
  readonly legacyDefaultPageSize: 10;
  /** The largest page size any resource may be read with. */
  readonly maxPageSize: 100;
  /** Characters in one opaque cursor. A cursor is minted by this server and is never long. */
  readonly cursorLength: 512;
};
export type ApiQueryErrorCode = 'PAGINATION_DIRECTION_CONFLICT' | 'PAGINATION_ANCHOR_REQUIRED' | 'PAGINATION_STYLE_CONFLICT' | 'PAGINATION_CURSOR_INVALID' | 'VALIDATION_FAILED' | 'VALIDATION_INVALID_ENUM' | 'VALIDATION_INVALID_DATE_RANGE' | 'VALIDATION_MONEY_PRECISION' | 'VALIDATION_URI_TOO_LONG' | 'QUERY_UNKNOWN_FILTER_FIELD' | 'QUERY_UNSUPPORTED_OPERATOR' | 'QUERY_FILTER_DEPTH_EXCEEDED' | 'QUERY_NESTING_LIMIT_EXCEEDED' | 'QUERY_SORT_NOT_ALLOWED' | 'QUERY_FIELD_NOT_SELECTABLE' | 'QUERY_EXPAND_NOT_ALLOWED' | 'QUERY_EXPAND_DEPTH_EXCEEDED' | 'QUERY_PAGE_LIMIT_EXCEEDED' | 'QUERY_CURSOR_INVALID' | 'QUERY_CURSOR_SORT_MISMATCH';
export declare class ApiQueryError extends DomainError<ApiQueryErrorCode> {
  readonly allowed: readonly string[] | undefined;
  constructor(code: ApiQueryErrorCode, message: string, context?: Readonly<Record<string, unknown>>);
}
export declare function isApiQueryError(value: unknown): value is ApiQueryError;
export declare function validateQueryStringLength(rawQueryString?: string | null): void;
export declare function formatSortKeys(sort: readonly SortKey[] | undefined): string;
export declare function resolveDefaultPageSize(defaultPageSize?: number, maxPageSize?: number): number;
export declare function resolveMaxPageSize(maxPageSize?: number): number;
export interface ConnectionPageSelection {
  readonly first?: number | null;
  readonly after?: string | null;
  readonly last?: number | null;
  readonly before?: string | null;
  readonly limit?: number | null;
  readonly offset?: number | null;
}
export interface OffsetConnection<T> {
  readonly nodes: readonly T[];
  readonly edges: readonly {
    readonly node: T;
    readonly cursor: string;
  }[];
  readonly totalCount: number;
  readonly pageInfo: {
    readonly hasNextPage: boolean;
    readonly hasPreviousPage: boolean;
    readonly startCursor: string | null;
    readonly endCursor: string | null;
  };
}
/** A zero-based row index encoded as standard, padded Base64. */
export declare function encodeOffsetCursor(offset: number): string;
/** Reject alternate encodings, including leading zeroes, omitted padding and unused bits. */
export declare function readCursorOffset(cursor: unknown): number;
/** Resolve an exclusive cursor or an offset before fetching a slice in display order. */
export declare function resolveConnectionWindow(selection?: ConnectionPageSelection | null): {
  skip: number;
  take: number;
};
/** Wrap an already sliced, authorized page. Supply the original width for short pages. */
export declare function connectionFromOffsetPage<T>(page?: {
  readonly items?: readonly T[];
  readonly total?: number;
} | null, skip?: number, take?: number): OffsetConnection<T>;
/** What a resolver answers about one of its fields on one resource. */
export interface DynamicQueryField {
  /** The value kind, which decides the operators a filter on the field accepts. */
  readonly kind: ApiQueryFieldKind;
  readonly filterable: boolean;
  readonly sortable: boolean;
}
export interface DynamicQueryFieldResolver {
  resolve(resource: string, key: string): DynamicQueryField | undefined;
}
/** A path a bound resolver answers: the field it names, and what the resolver says about it. */
export interface ResolvedDynamicQueryField {
  readonly ref: DynamicQueryFieldRef;
  readonly field: DynamicQueryField;
}
/** Create a separate registry for each independent host or request. */
export declare class DynamicQueryFields {
  #private;
  register(prefix: string, resolver: DynamicQueryFieldResolver): () => void;
  get(prefix: string): DynamicQueryFieldResolver | undefined;
}
export declare function isDynamicQueryFieldKey(key: string): boolean;
export declare function findDynamicQueryField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined;
export declare function findDynamicFilterField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined;
export declare function findDynamicSortField(path: string, schema?: ApiQuerySchema): ResolvedDynamicQueryField | undefined;
/** The value domain of a filterable field, as the resource's metadata declares it. */
export type ApiQueryFieldKind = 'ID' | 'STRING' | 'NUMBER' | 'DECIMAL' | 'BOOLEAN' | 'DATE' | 'ENUM' | 'JSON';
export interface ApiQuerySchema {
  /** The public name: `role`, never a storage-qualified name. */
  readonly resource: string;
  /** Fields a caller may filter on. A dotted entry is a one-level relation path. */
  readonly filterable?: readonly string[];
  /** Fields a caller may sort by. Sorting and filtering are independent allow-lists. */
  readonly sortable?: readonly string[];
  /** Paths a caller may ask for in a sparse fieldset. */
  readonly selectable?: readonly string[];
  /** Relations a caller may expand, as dotted paths. */
  readonly expandable?: readonly string[];
  /** Fields the free-text parameter searches. */
  readonly searchable?: readonly string[];
  /** The sort applied when a caller asks for none. Required for cursor pagination. */
  readonly defaultSort?: readonly string[];
  /** The kind of each filterable field, which decides the operators it accepts. */
  readonly kinds?: Readonly<Record<string, ApiQueryFieldKind>>;
  /** The page size used when a caller asks for none. Twenty when unset. */
  readonly defaultPageSize?: number;
  /** The largest page a caller may ask for. One hundred when unset, never above it. */
  readonly maxPageSize?: number;
  /** Set when counting the filtered set is an estimate rather than an exact count. */
  readonly totalIsApproximate?: boolean;
  /** The host supplies only the field resolvers visible in this scope. */
  readonly dynamicFields?: Pick<DynamicQueryFields, 'get'>;
}
/** Check host metadata before passing it to the parsers. Trust only host-provided resolvers. */
export declare function isApiQuerySchema(value: unknown): value is ApiQuerySchema;
/** The raw wire values a request carries, before any of them have been interpreted. */
export interface ApiQueryParams {
  /** Filter conditions: the nested object the query-string parser produced, or a JSON string. */
  readonly filter?: unknown;
  /** Sort keys: `-createdAt,name`, a list of tokens, or a list of `{ field, direction }`. */
  readonly sort?: unknown;
  /** The page: `{ number, limit, after, before }`, in any of the shapes the wire allows. */
  readonly page?: unknown;
  /** Sparse fieldset: `id,title,lines.sku`, a list, or an object with truthy leaves. */
  readonly fields?: unknown;
  /** Relation expansion: `customer,lines.variant`, or a list. */
  readonly expand?: unknown;
  /** Free text over the resource's declared searchable fields. */
  readonly q?: unknown;
  /** Whether soft-deleted rows are included. */
  readonly withDeleted?: unknown;
  /** The public name, when the caller knows it independently of the schema. */
  readonly resource?: string;
  /** Request-scoped overrides, forwarded rather than interpreted. */
  readonly context?: ApiQueryContext;
  /** Whether the values came from the legacy single-JSON parameter. */
  readonly legacy?: boolean;
}
export declare function parsePage(raw: unknown, schema?: ApiQuerySchema, sort?: readonly SortKey[]): PageRequest;
export declare function parseSearch(raw: unknown): string | undefined;
export declare function toApiQuery(params: ApiQueryParams, schema?: ApiQuerySchema): ApiQuery;
export declare function toSkip(query: ApiQuery): number;
export declare function pageNumberFromOffset(offset: unknown, limit: number): number;
export declare function parseSort(raw: unknown, schema?: ApiQuerySchema): SortKey[];
export declare function parseSortFromLegacyOrder(order: unknown, schema?: ApiQuerySchema): SortKey[];
export declare function resolveEffectiveSort(requested: readonly SortKey[], schema?: ApiQuerySchema): SortKey[];
export declare function parseFields(raw: unknown, schema?: ApiQuerySchema): FieldSelection | undefined;
export declare function flattenSelectObject(value: unknown): string[];
export declare function parseExpand(raw: unknown, schema?: ApiQuerySchema): string[];
/** Project own properties of authorized records and their to-many relations. */
export declare function applyProjection(rows: readonly Record<string, unknown>[], selection?: FieldSelection): readonly Record<string, unknown>[];
export declare const FILTER_OPERATORS_BY_KIND: Readonly<Record<ApiQueryFieldKind, readonly FilterOperator[]>>;
export declare const DEFAULT_FILTER_OPERATORS: readonly FilterOperator[];
/** The operators a field accepts, given its declared kind. */
export declare function operatorsForKind(kind: ApiQueryFieldKind | undefined): readonly FilterOperator[];
export declare function validateFilterLimits(raw: unknown, schema?: ApiQuerySchema): void;
export declare function parseFilter(raw: unknown, schema?: ApiQuerySchema): FilterNode | undefined;
export { CursorCodec, type CursorPayload };
```
