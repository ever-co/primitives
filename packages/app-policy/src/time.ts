// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const timeForm = /^([0-9]{4})-([0-9]{2})-([0-9]{2})T([0-9]{2}):([0-9]{2}):([0-9]{2})(?:\.([0-9]{3}))?Z$/;
const spanForm = /^P(?=[0-9]|T[0-9])(?:([0-9]{1,5})D)?(?:T(?=[0-9])(?:([0-9]{1,5})H)?(?:([0-9]{1,5})M)?(?:([0-9]{1,5})S)?)?$/;

/** Milliseconds since 1970 of a time such as `2026-12-01T12:00:00Z`, or undefined if there is no such time. */
export function timeOf(text: string): number | undefined {
  const [year = 0, month = 0, day = 0, hour = 0, minute = 0, second = 0, part = 0] = (timeForm.exec(text) ?? []).slice(1).map(digits => Number(digits ?? 0));
  if (year < 1970 || hour > 23 || minute > 59 || second > 59) return undefined;
  const time = Date.UTC(year, month - 1, day, hour, minute, second, part);
  const found = new Date(time);
  // A day such as the 30th of February becomes another one.
  return found.getUTCMonth() === month - 1 && found.getUTCDate() === day ? time : undefined;
}

/** Milliseconds of a duration such as `PT24H` or `P30D`. */
export function spanOf(text: string): number | undefined {
  const found = spanForm.exec(text);
  if (!found) return undefined;
  const [days = 0, hours = 0, minutes = 0, seconds = 0] = found.slice(1).map(digits => Number(digits ?? 0));
  return ((days * 24 + hours) * 60 + minutes) * 60_000 + seconds * 1000;
}
