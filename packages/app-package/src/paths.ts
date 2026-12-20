// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

import { isAssigned } from './characters.js';

export type PackageCode = 'package_unsafe' | 'path_too_long' | 'not_ascii' | 'migration_mark';

export type PackageReason =
  /** The path starts at the root of a disk. */
  | 'path_absolute'
  /** The path has a `..` segment. */
  | 'path_outside'
  /** The path is not written in a way that every system reads alike. */
  | 'path_form'
  /** A segment is the name of a device on some system. */
  | 'path_reserved'
  /** The path is there twice, also in other letter case or Unicode form, or is a folder of another path. */
  | 'path_twice'
  /** The entry is a link, a folder, a device or an extension. */
  | 'not_a_file'
  /** There are more or fewer bytes or entries than stated. */
  | 'not_as_stated'
  /** The archive is not written in its one form. */
  | 'archive_form'
  /** A JSON part is not in its one form or has other fields than it must have. */
  | 'json_form'
  /** A value of the configuration is not allowed. */
  | 'value_form'
  /** Something is not there that the form of the app needs or that the configuration names. */
  | 'part_missing'
  /** The form of the app cannot have this part. */
  | 'part_forbidden'
  /** The path of a migration does not start with the name of a database. */
  | 'migration_path'
  /** A migration says something else about itself than the configuration, or not in its first line. */
  | 'migration_mark'
  /** The packages of one index belong to different apps or versions. */
  | 'not_one_app'
  /** An index has two packages of one form. */
  | 'form_twice'
  | 'path_too_long'
  | 'not_ascii';

export interface PackageIssue {
  readonly code: PackageCode;
  readonly reason: PackageReason;
  /** A path, a part of the package or a field of its configuration. Empty when the issue belongs to a whole archive. */
  readonly path: string;
}

const spoiled = /[\0-\x1f\x7f-\x9f\\<>:"|?*]|\p{Surrogate}/u;
const device = /^(?:con|prn|aux|nul|conin\$|conout\$|(?:com|lpt)[1-9\u00b9\u00b2\u00b3]) *(?:\.|$)/i;
/** The folder of Git itself. The second one is its short name on Windows. */
const repository = /^(?:\.git|git~1)$/i;

export function issue(reason: PackageReason, path = ''): PackageIssue {
  const own = reason === 'path_too_long' || reason === 'not_ascii' || reason === 'migration_mark';
  const code = own ? reason : 'package_unsafe';
  return Object.freeze({ code, reason, path });
}

/**
 * Split a path into the two fields of an archive entry. A path of at most 100 bytes stands whole in the name.
 * A longer one is split at its last slash that leaves at most 155 bytes before and at most 100 after it.
 */
export function splitPath(path: Uint8Array): readonly [prefix: Uint8Array, name: Uint8Array] | null {
  if (path.length <= 100) return [path.subarray(0, 0), path];
  const at = path.lastIndexOf(0x2f, 155);
  return at > 0 && path.length <= 255 && path.length - at - 1 <= 100 && path.length > at + 1
    ? [path.subarray(0, at), path.subarray(at + 1)] : null;
}

/** Check one path on its own. Null means that it may stand in a package. */
export function pathReason(path: string): PackageReason | null {
  if (path.startsWith('/')) return 'path_absolute';
  const segments = path.split('/');
  if (segments.includes('..')) return 'path_outside';
  if (spoiled.test(path) || !isAssigned(path) || segments.some(segment => segment === '' || /[. ]$/.test(segment))) return 'path_form';
  if (segments.some(segment => device.test(segment) || repository.test(segment))) return 'path_reserved';
  return splitPath(new TextEncoder().encode(path)) ? null : 'path_too_long';
}

/**
 * Two paths with the same key are one file on a system that ignores letter case or the Unicode form.
 * The last step is lowercase, because a later Unicode version may give an old letter its first capital. A path
 * with a newer character is refused anyway, and is compared as it is.
 */
function folded(path: string): string {
  if (!isAssigned(path)) return path;
  return path.normalize('NFC').toLowerCase().toUpperCase().toLowerCase().normalize('NFC');
}

/** Give the positions of the paths that another one already takes. */
export function conflicts(paths: readonly string[]): number[] {
  const files = new Map<string, number>();
  const found = new Set<number>();
  for (const [index, path] of paths.entries()) {
    const key = folded(path);
    if (files.has(key)) found.add(index);
    else files.set(key, index);
  }
  for (const key of files.keys()) {
    for (let at = key.indexOf('/', 1); at > 0; at = key.indexOf('/', at + 1)) {
      const file = files.get(key.slice(0, at));
      if (file !== undefined) found.add(file);
    }
  }
  return [...found].sort((a, b) => a - b);
}
