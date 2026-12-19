// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const utf8 = '; charset=utf-8';

const types = new Map(Object.entries({
  css: 'text/css' + utf8,
  csv: 'text/csv' + utf8,
  htm: 'text/html' + utf8,
  html: 'text/html' + utf8,
  ics: 'text/calendar' + utf8,
  js: 'text/javascript' + utf8,
  md: 'text/markdown' + utf8,
  mjs: 'text/javascript' + utf8,
  txt: 'text/plain' + utf8,
  vtt: 'text/vtt' + utf8,

  atom: 'application/atom+xml',
  geojson: 'application/geo+json',
  gz: 'application/gzip',
  json: 'application/json',
  jsonld: 'application/ld+json',
  pdf: 'application/pdf',
  rss: 'application/rss+xml',
  wasm: 'application/wasm',
  webmanifest: 'application/manifest+json',
  xhtml: 'application/xhtml+xml',
  xml: 'application/xml',
  yaml: 'application/yaml',
  yml: 'application/yaml',
  zip: 'application/zip',

  apng: 'image/apng',
  avif: 'image/avif',
  bmp: 'image/bmp',
  gif: 'image/gif',
  ico: 'image/vnd.microsoft.icon',
  jpeg: 'image/jpeg',
  jpg: 'image/jpeg',
  jxl: 'image/jxl',
  png: 'image/png',
  svg: 'image/svg+xml',
  tif: 'image/tiff',
  tiff: 'image/tiff',
  webp: 'image/webp',

  otf: 'font/otf',
  ttf: 'font/ttf',
  woff: 'font/woff',
  woff2: 'font/woff2',

  aac: 'audio/aac',
  flac: 'audio/flac',
  m4a: 'audio/mp4',
  mp3: 'audio/mpeg',
  oga: 'audio/ogg',
  ogg: 'audio/ogg',
  opus: 'audio/ogg',
  wav: 'audio/wav',
  weba: 'audio/webm',
  mp4: 'video/mp4',
  mov: 'video/quicktime',
  ogv: 'video/ogg',
  webm: 'video/webm',

  glb: 'model/gltf-binary',
  gltf: 'model/gltf+json',
}));

/** Name the media type of a static file by the ending of its path. An unknown ending gives plain bytes. */
export function mediaTypeOf(path: string): string {
  const ending = (/\.([^.]*)$/.exec(path)?.[1] ?? '').replace(/[A-Z]/g, letter => letter.toLowerCase());
  return types.get(ending) ?? 'application/octet-stream';
}
