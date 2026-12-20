# API report

## dist/index.d.cts

```ts
/** A two-dimensional GeoJSON point, in degrees. Longitude comes first. */
export interface GeoPoint {
  readonly type: 'Point';
  readonly coordinates: readonly [longitude: number, latitude: number];
}
/** Validate an unknown point and copy just its geometry. Invalid values return null. */
export declare function parsePoint(value: unknown): GeoPoint | null;
/** Shortest spherical arc in whole millimetres. Throws RangeError for invalid points. */
export declare function distanceMillimeters(from: GeoPoint, to: GeoPoint): number;
/** Inclusive boundary on the same integer distance returned to the caller. */
export declare function withinRadius(from: GeoPoint, to: GeoPoint, radiusMillimeters: number): boolean;
```

## dist/index.d.ts

```ts
/** A two-dimensional GeoJSON point, in degrees. Longitude comes first. */
export interface GeoPoint {
  readonly type: 'Point';
  readonly coordinates: readonly [longitude: number, latitude: number];
}
/** Validate an unknown point and copy just its geometry. Invalid values return null. */
export declare function parsePoint(value: unknown): GeoPoint | null;
/** Shortest spherical arc in whole millimetres. Throws RangeError for invalid points. */
export declare function distanceMillimeters(from: GeoPoint, to: GeoPoint): number;
/** Inclusive boundary on the same integer distance returned to the caller. */
export declare function withinRadius(from: GeoPoint, to: GeoPoint, radiusMillimeters: number): boolean;
```
