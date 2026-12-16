// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD


import { parseCron } from './cron.js';

const WEEKDAYS = ['Sunday', 'Monday', 'Tuesday', 'Wednesday', 'Thursday', 'Friday', 'Saturday'];

function pad(value: string | number): string {
  return String(value).padStart(2, '0');
}

export function describeCron(expr: string | null | undefined): string {
  if (!expr) return '';
  const trimmed = expr.trim();
  if (trimmed.toLowerCase() === 'manual') return 'Manual';
  const parts = trimmed.split(/\s+/);
  if (parts.length !== 5) return trimmed;

  try {
    parseCron(trimmed);
  } catch {
    return trimmed;
  }
  const [min = '', hour = '', dom = '', month = '', dow = ''] = parts;
  const isLiteral = (token: string) => /^\d+$/.test(token);

  const allWild = dom === '*' && month === '*' && dow === '*';

  if (min === '*' && hour === '*' && allWild) return 'Every minute';

  const minStep = /^\*\/(\d+)$/.exec(min);
  if (minStep && hour === '*' && allWild) {
    const n = Number(minStep[1]);
    return n === 1 ? 'Every minute' : `Every ${n} minutes`;
  }

  if (isLiteral(min) && hour === '*' && allWild) return 'Every hour';

  const hourStep = /^\*\/(\d+)$/.exec(hour);
  if (isLiteral(min) && hourStep && allWild) {
    const n = Number(hourStep[1]);
    return n === 1 ? 'Every hour' : `Every ${n} hours`;
  }

  if (isLiteral(min) && isLiteral(hour) && dom === '*' && month === '*' && dow === '*') {
    return `Every day at ${pad(hour)}:${pad(min)}`;
  }

  if (isLiteral(min) && isLiteral(hour) && dom === '*' && month === '*' && isLiteral(dow)) {
    const day = WEEKDAYS[Number(dow) % 7] ?? `day ${dow}`;
    return `Every ${day} at ${pad(hour)}:${pad(min)}`;
  }

  if (isLiteral(min) && isLiteral(hour) && isLiteral(dom) && month === '*' && dow === '*') {
    return `Monthly on day ${dom} at ${pad(hour)}:${pad(min)}`;
  }

  return trimmed;
}

export function describeWorkCadence(
  cadence: string | null | undefined,
): string {
  switch (cadence) {
    case 'hourly':
      return 'Every hour';
    case 'every_3_hours':
      return 'Every 3 hours';
    case 'every_8_hours':
      return 'Every 8 hours';
    case 'every_12_hours':
      return 'Every 12 hours';
    case 'daily':
      return 'Every day';
    case 'weekly':
      return 'Every week';
    case 'monthly':
      return 'Every month';
    default:
      return cadence ? String(cadence) : '';
  }
}

export function describeEventDriven(): string {
  return 'On event';
}

export function describeIntervalMinutes(minutes: number | null | undefined): string {
  if (!minutes || minutes <= 0) return '';
  if (minutes === 1) return 'Every minute';
  if (minutes % 60 === 0) {
    const hours = minutes / 60;
    return hours === 1 ? 'Every hour' : `Every ${hours} hours`;
  }
  return `Every ${minutes} minutes`;
}
