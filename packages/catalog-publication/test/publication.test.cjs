// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

const { listingDecision, planPublications, PublicationError } = require('../dist/index.cjs');
const cases = require('../../../spec/catalog-publication/vectors/publication.json');

const channel = ([channelId, status]) => ({ channelId, status });
const history = ([channelId, status, publishedAt, unpublishedAt]) =>
  ({ channelId, status, publishedAt, unpublishedAt });
const change = ([channelId, status, firstPublishedAt]) => ({ channelId, status, firstPublishedAt });

function run(row) {
  if (row.listing) {
    const [enabled, lifecycleActive, channelId, product, variant] = row.listing;
    return listingDecision({ enabled, lifecycleActive, channelId, product: product.map(channel), variant: variant.map(channel) });
  }
  const [mode, now, current, changes] = row.plan;
  const { upserts, removed } = planPublications(current.map(history), changes.map(change), mode, now);
  return [upserts.map(r => [r.channelId, r.status, r.publishedAt, r.unpublishedAt]), removed];
}

test.each(cases)('$id', row => {
  if (typeof row.expected === 'string' && row.expected.startsWith('PUBLICATION_')) {
    expect(() => run(row)).toThrow(expect.objectContaining({ code: row.expected }));
  } else {
    expect(run(row)).toEqual(row.expected);
  }
});

const active = { channelId: 'web', status: 'ACTIVE' };
const valid = { enabled: true, lifecycleActive: true, channelId: 'web', product: [active], variant: [] };

test('inputs must be complete, including the variant snapshot', () => {
  for (const invalid of [null, {}, { ...valid, variant: undefined }, { ...valid, enabled: 1 },
    { ...valid, product: [null] }, { ...valid, variant: new Array(1) }]) {
    expect(() => listingDecision(invalid)).toThrow(expect.objectContaining({ code: 'PUBLICATION_INVALID_INPUT' }));
  }
  expect(() => listingDecision({ ...valid, channelId: String.fromCharCode(0xdfff) })).toThrow(
    expect.objectContaining({ code: 'PUBLICATION_INVALID_CHANNEL' })
  );
  expect(() => planPublications([active], [], 'replace', 0)).toThrow(PublicationError);
});

test('reject non-integer clocks even on an empty replacement', () => {
  for (const invalid of [0.25, NaN, Infinity, '0', null, undefined]) {
    expect(() => planPublications([], [], 'replace', invalid)).toThrow(
      expect.objectContaining({ code: 'PUBLICATION_INVALID_TIME' })
    );
  }
});

test('a later invalid entry cannot mutate a prior record or an earlier plan', () => {
  const update = { ...active };
  const initial = planPublications([], [update], 'patch', 0);
  update.channelId = 'another';
  expect(initial.upserts[0].channelId).toBe('web');
  expect([initial, initial.upserts, initial.upserts[0], initial.removed].every(Object.isFrozen)).toBe(true);
  expect(() => planPublications(initial.upserts, [active, active], 'replace', 1)).toThrow(PublicationError);
  const withdrawn = planPublications(initial.upserts, [{ ...active, status: 'ARCHIVED' }], 'patch', 2);
  expect(listingDecision({ ...valid, variant: withdrawn.upserts })).toBe('VARIANT_UNPUBLISHED');
  const again = planPublications(withdrawn.upserts, [active], 'patch', 3);
  expect(again).toEqual(initial);
});

test('every product restriction wins over any variant row', () => {
  for (const enabled of [false, true]) {
    for (const lifecycleActive of [false, true]) {
      for (const product of [[], [active], [{ ...active, status: 'ARCHIVED' }]]) {
        for (const variant of [[], [active], [{ ...active, channelId: 'store' }], [{ ...active, status: 'DRAFT' }]]) {
          const listed = listingDecision({ ...valid, enabled, lifecycleActive, product, variant }) === 'LISTED';
          const expected = enabled && lifecycleActive && product[0] === active && (!variant.length || variant[0] === active);
          expect(listed).toBe(expected);
        }
      }
    }
  }
});
