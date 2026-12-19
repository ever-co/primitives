# API report

## dist/index.d.cts

```ts
import { AppIssue } from "@ever-co/app-spec";
type Text = string | undefined;
type Flag = boolean | undefined;
type Amount = number | undefined;
type Texts = readonly string[] | undefined;
type Flags = readonly boolean[] | undefined;
/** What a target offers for one type of need. */
interface OfferedNeed {
  readonly available?: Flag;
  /** Engines of a database, such as `postgres`. */
  readonly engines?: Texts;
  /** The extensions of each engine. */
  readonly extensions?: Readonly<Record<string, readonly string[]>> | undefined;
  /** The newest version of each engine. The engine of a cache is `redis`. */
  readonly versions?: Readonly<Record<string, string>> | undefined;
  /** The values of an option that the target offers. */
  readonly options?: {
    readonly consistency?: Texts;
    readonly metric?: Texts;
    readonly deadLetter?: Flags;
    readonly public?: Flags;
  } | undefined;
  readonly limits?: Readonly<Record<string, number>> | undefined;
  /** Whether the data stays in the region: `kept`, `preferred` or `none`. */
  readonly region?: Text;
}
/**
 * What a target can do. What is not in the report is not offered, but a limit that is not in it does not exist. Fields
 * that this package does not know are kept.
 */
interface CapabilityReport {
  readonly target?: Text;
  /** Kind of the target, such as `node`. */
  readonly kind: string;
  /** Forms that run there: `container`, `worker`, `static`. */
  readonly forms?: Texts;
  /** Forms beside which the target can run more containers for the same app. */
  readonly helpers?: Texts;
  readonly needs?: Readonly<Record<string, OfferedNeed>> | undefined;
  readonly domain?: {
    readonly own?: Flag;
    readonly wildcard?: Flag;
    readonly freeAddress?: Flag;
  } | undefined;
  readonly plan?: {
    readonly name?: Text;
    readonly workers?: Amount;
    readonly cpuMs?: Amount;
    readonly requestsPerDay?: Amount;
    readonly schedules?: Amount;
    readonly bundleBytes?: Amount;
    readonly startMs?: Amount;
    readonly memoryMb?: Amount;
    readonly timerCallsPerMinute?: Amount;
  } | undefined;
  readonly assets?: {
    readonly files?: Amount;
    readonly fileBytes?: Amount;
  } | undefined;
  readonly regions?: Texts;
  readonly gradualStart?: Flag;
  readonly services?: {
    /** Whether an app can send mail. */
    readonly mail?: Flag;
    /** Whether an app can get mail. */
    readonly mailIn?: Flag;
    readonly eventRetries?: Flag;
    readonly websocket?: Text;
    readonly requestBody?: Text;
  } | undefined;
  /** Whether nobody can reach an app there without the platform. */
  readonly privateNetwork?: Flag;
  /** When the report was made. */
  readonly checkedAt?: Text;
}
/**
 * Read a stored or received report. `undefined` means that a field is wrong. Then nothing is known about the target, so
 * do not say that an app fits there.
 */
export declare function readCapabilityReport(value: unknown): CapabilityReport | undefined;
/** What a target does for one need of the app. */
interface ResolvedNeed {
  /** Place of the need in the document, as a JSON Pointer. */
  readonly path: string;
  readonly name: string;
  readonly type: string;
  /**
   * `new`: the target makes it. `external`: the target does not have it, and the person gives the address of an own one.
   * `off`: the target does not have it, and the app works without it.
   */
  readonly how: 'new' | 'external' | 'off';
  /** The engine of a database that the target makes. */
  readonly engine?: string;
  /** Whether the data stays in the region, if the report says it. */
  readonly region?: string;
}
/** What an installed app has for a need. An entry of `needs` from an earlier comparison is one. */
type SettledNeed = Pick<ResolvedNeed, 'name' | 'type' | 'how' | 'engine'>;
interface Comparison {
  /** What is in the way. Without an issue of the level `error` the app can run there. */
  readonly issues: readonly AppIssue[];
  /** The first form of the app that the target runs. */
  readonly form?: string;
  /** The needs that are settled, in the order of the document. A need with an issue is not here. */
  readonly needs: readonly ResolvedNeed[];
  /** If the app cannot run there, the other targets where it can, in the order in which they were given. */
  readonly fits: readonly string[];
}
interface ComparisonOptions {
  /** Name of the environment, such as `staging`. */
  readonly environment?: string;
  /**
   * What the app has for its needs, if it is installed on this target. It keeps that, or there is an issue. Without it a
   * later comparison may choose another engine, and the data would stay behind.
   */
  readonly settled?: readonly SettledNeed[];
  /** Reports of other targets. There everything is new. */
  readonly others?: readonly CapabilityReport[];
}
/**
 * Whether an app can run on a target, and what the target does for each of its needs. Pure and without I/O: the same
 * document and the same reports give the same answer.
 *
 * Check the document first, also for this target and environment. This function does not look for mistakes in it, and
 * reads what is wrong as if it were not there.
 */
export declare function compareWithTarget(document: unknown, report: CapabilityReport, { environment, settled, others }?: ComparisonOptions): Comparison;
export type { CapabilityReport, Comparison, ComparisonOptions, OfferedNeed, ResolvedNeed, SettledNeed };
```

## dist/index.d.ts

```ts
import { AppIssue } from "@ever-co/app-spec";
type Text = string | undefined;
type Flag = boolean | undefined;
type Amount = number | undefined;
type Texts = readonly string[] | undefined;
type Flags = readonly boolean[] | undefined;
/** What a target offers for one type of need. */
interface OfferedNeed {
  readonly available?: Flag;
  /** Engines of a database, such as `postgres`. */
  readonly engines?: Texts;
  /** The extensions of each engine. */
  readonly extensions?: Readonly<Record<string, readonly string[]>> | undefined;
  /** The newest version of each engine. The engine of a cache is `redis`. */
  readonly versions?: Readonly<Record<string, string>> | undefined;
  /** The values of an option that the target offers. */
  readonly options?: {
    readonly consistency?: Texts;
    readonly metric?: Texts;
    readonly deadLetter?: Flags;
    readonly public?: Flags;
  } | undefined;
  readonly limits?: Readonly<Record<string, number>> | undefined;
  /** Whether the data stays in the region: `kept`, `preferred` or `none`. */
  readonly region?: Text;
}
/**
 * What a target can do. What is not in the report is not offered, but a limit that is not in it does not exist. Fields
 * that this package does not know are kept.
 */
interface CapabilityReport {
  readonly target?: Text;
  /** Kind of the target, such as `node`. */
  readonly kind: string;
  /** Forms that run there: `container`, `worker`, `static`. */
  readonly forms?: Texts;
  /** Forms beside which the target can run more containers for the same app. */
  readonly helpers?: Texts;
  readonly needs?: Readonly<Record<string, OfferedNeed>> | undefined;
  readonly domain?: {
    readonly own?: Flag;
    readonly wildcard?: Flag;
    readonly freeAddress?: Flag;
  } | undefined;
  readonly plan?: {
    readonly name?: Text;
    readonly workers?: Amount;
    readonly cpuMs?: Amount;
    readonly requestsPerDay?: Amount;
    readonly schedules?: Amount;
    readonly bundleBytes?: Amount;
    readonly startMs?: Amount;
    readonly memoryMb?: Amount;
    readonly timerCallsPerMinute?: Amount;
  } | undefined;
  readonly assets?: {
    readonly files?: Amount;
    readonly fileBytes?: Amount;
  } | undefined;
  readonly regions?: Texts;
  readonly gradualStart?: Flag;
  readonly services?: {
    /** Whether an app can send mail. */
    readonly mail?: Flag;
    /** Whether an app can get mail. */
    readonly mailIn?: Flag;
    readonly eventRetries?: Flag;
    readonly websocket?: Text;
    readonly requestBody?: Text;
  } | undefined;
  /** Whether nobody can reach an app there without the platform. */
  readonly privateNetwork?: Flag;
  /** When the report was made. */
  readonly checkedAt?: Text;
}
/**
 * Read a stored or received report. `undefined` means that a field is wrong. Then nothing is known about the target, so
 * do not say that an app fits there.
 */
export declare function readCapabilityReport(value: unknown): CapabilityReport | undefined;
/** What a target does for one need of the app. */
interface ResolvedNeed {
  /** Place of the need in the document, as a JSON Pointer. */
  readonly path: string;
  readonly name: string;
  readonly type: string;
  /**
   * `new`: the target makes it. `external`: the target does not have it, and the person gives the address of an own one.
   * `off`: the target does not have it, and the app works without it.
   */
  readonly how: 'new' | 'external' | 'off';
  /** The engine of a database that the target makes. */
  readonly engine?: string;
  /** Whether the data stays in the region, if the report says it. */
  readonly region?: string;
}
/** What an installed app has for a need. An entry of `needs` from an earlier comparison is one. */
type SettledNeed = Pick<ResolvedNeed, 'name' | 'type' | 'how' | 'engine'>;
interface Comparison {
  /** What is in the way. Without an issue of the level `error` the app can run there. */
  readonly issues: readonly AppIssue[];
  /** The first form of the app that the target runs. */
  readonly form?: string;
  /** The needs that are settled, in the order of the document. A need with an issue is not here. */
  readonly needs: readonly ResolvedNeed[];
  /** If the app cannot run there, the other targets where it can, in the order in which they were given. */
  readonly fits: readonly string[];
}
interface ComparisonOptions {
  /** Name of the environment, such as `staging`. */
  readonly environment?: string;
  /**
   * What the app has for its needs, if it is installed on this target. It keeps that, or there is an issue. Without it a
   * later comparison may choose another engine, and the data would stay behind.
   */
  readonly settled?: readonly SettledNeed[];
  /** Reports of other targets. There everything is new. */
  readonly others?: readonly CapabilityReport[];
}
/**
 * Whether an app can run on a target, and what the target does for each of its needs. Pure and without I/O: the same
 * document and the same reports give the same answer.
 *
 * Check the document first, also for this target and environment. This function does not look for mistakes in it, and
 * reads what is wrong as if it were not there.
 */
export declare function compareWithTarget(document: unknown, report: CapabilityReport, { environment, settled, others }?: ComparisonOptions): Comparison;
export type { CapabilityReport, Comparison, ComparisonOptions, OfferedNeed, ResolvedNeed, SettledNeed };
```
