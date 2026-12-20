// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

type Text = string | undefined;
type Flag = boolean | undefined;
type Amount = number | undefined;
type Texts = readonly string[] | undefined;
type Flags = readonly boolean[] | undefined;

/** What a target offers for one type of need. */
export interface OfferedNeed {
  readonly available?: Flag;
  /** Engines of a database, such as `postgres`. */
  readonly engines?: Texts;
  /** The extensions of each engine. */
  readonly extensions?: Readonly<Record<string, readonly string[]>> | undefined;
  /** The newest version of each engine. The engine of a cache is `redis`. */
  readonly versions?: Readonly<Record<string, string>> | undefined;
  /** The values of an option that the target offers. */
  readonly options?: {
    readonly consistency?: Texts; readonly metric?: Texts; readonly deadLetter?: Flags; readonly public?: Flags;
  } | undefined;
  readonly limits?: Readonly<Record<string, number>> | undefined;
  /** Whether the data stays in the region: `kept`, `preferred` or `none`. */
  readonly region?: Text;
}

/**
 * What a target can do. What is not in the report is not offered, but a limit that is not in it does not exist. Fields
 * that this package does not know are kept.
 */
export interface CapabilityReport {
  readonly target?: Text;
  /** Kind of the target, such as `node`. */
  readonly kind: string;
  /** Forms that run there: `container`, `worker`, `static`. */
  readonly forms?: Texts;
  /** Forms beside which the target can run more containers for the same app. */
  readonly helpers?: Texts;
  readonly needs?: Readonly<Record<string, OfferedNeed>> | undefined;
  readonly domain?: { readonly own?: Flag; readonly wildcard?: Flag; readonly freeAddress?: Flag } | undefined;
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
  readonly assets?: { readonly files?: Amount; readonly fileBytes?: Amount } | undefined;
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

export type Block = Readonly<Record<string, unknown>>;
type Test = (value: unknown) => boolean;

export function isBlock(value: unknown): value is Block {
  return typeof value === 'object' && value !== null && !Array.isArray(value);
}

const isText: Test = value => typeof value === 'string';
const isFlag: Test = value => typeof value === 'boolean';
const isAmount: Test = value => Number.isFinite(value) && value as number >= 0;
const listOf = (test: Test): Test => value => Array.isArray(value) && value.every(test);
const areTexts = listOf(isText);
const recordOf = (test: Test): Test => value => isBlock(value) && Object.values(value).every(test);
/** A block whose known fields are right. `null` stands for a field that is not there. */
const blockWith = (fields: Readonly<Record<string, Test>>): Test => value =>
  isBlock(value) && Object.entries(fields).every(([name, test]) => (Object.hasOwn(value, name) ? value[name] : null) === null || test(value[name]));
const each = (names: string, test: Test) => Object.fromEntries(names.split(' ').map(name => [name, test]));

const isReport = blockWith({
  ...each('target checkedAt', isText),
  ...each('forms helpers regions', areTexts),
  ...each('gradualStart privateNetwork', isFlag),
  needs: recordOf(blockWith({
    available: isFlag, engines: areTexts, extensions: recordOf(areTexts), versions: recordOf(isText),
    options: blockWith({ ...each('consistency metric', areTexts), ...each('deadLetter public', listOf(isFlag)) }),
    limits: recordOf(isAmount), region: isText,
  })),
  domain: blockWith(each('own wildcard freeAddress', isFlag)),
  plan: blockWith({
    name: isText, ...each('workers cpuMs requestsPerDay schedules bundleBytes startMs memoryMb timerCallsPerMinute', isAmount),
  }),
  assets: blockWith(each('files fileBytes', isAmount)),
  services: blockWith({ ...each('mail mailIn eventRetries', isFlag), ...each('websocket requestBody', isText) }),
});

/**
 * Read a stored or received report. `undefined` means that a field is wrong. Then nothing is known about the target, so
 * do not say that an app fits there.
 */
export function readCapabilityReport(value: unknown): CapabilityReport | undefined {
  return isBlock(value) && typeof value['kind'] === 'string' && isReport(value) ? value as unknown as CapabilityReport : undefined;
}
