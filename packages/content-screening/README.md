# @ever-co/content-screening

Decide whether user content may be shown from the scores of any checker. A checker is whatever looks at the content: a moderation endpoint, a classifier you run yourself, a model that can see. This package calls none of them. It turns their answers into one scale and applies your limits.

```ts
import { decide, readModeration, type Policy } from '@ever-co/content-screening';

const policy: Policy = {
  sexual: { review: 300, refuse: 600 },
  violence: { refuse: 700 },
};

const reading = readModeration('endpoint', 'image', {
  results: [
    {
      category_scores: { sexual: 0.02, violence: 0.9 },
      category_applied_input_types: { sexual: ['text', 'image'], violence: ['text', 'image'] },
    },
  ],
});

decide(policy, [reading]); // { outcome: 'refuse', categories: ['violence'] }
decide(policy, []); // { outcome: 'unavailable', categories: ['sexual', 'violence'] }
```

A category that no checker judged is never taken as clean: the outcome is `unavailable`, and the content stays hidden until it was judged. A refusal stands even when another checker did not answer.

| Reader            | Reads                                                                             |
| ----------------- | --------------------------------------------------------------------------------- |
| `readModeration`  | a moderation endpoint's `category_scores`, for a text or an image                 |
| `readLikelihoods` | fields that go from `VERY_UNLIKELY` to `VERY_LIKELY`                              |
| `readLabels`      | a classifier's list of `{ label, score }`                                         |
| `readJudgement`   | a model's answer to `JUDGEMENT_INSTRUCTIONS`, in the shape of `judgementSchema()` |

| Category        | Content that shows or expresses                   |
| --------------- | ------------------------------------------------- |
| `sexual`        | nudity or sexual acts                             |
| `sexual-minors` | a minor in a sexual way                           |
| `suggestive`    | something revealing or suggestive, without nudity |
| `violence`      | a person or an animal being hurt or threatened    |
| `graphic`       | blood, injuries or dead bodies                    |
| `hate`          | hate symbols, or an attack on a protected group   |
| `harassment`    | mocking or threatening a particular person        |
| `self-harm`     | self-harm, or encouragement of it                 |
| `illicit`       | drugs, weapons for sale or other unlawful goods   |

`readMotion(bytes)` tells whether a PNG, JPEG, GIF or WebP picture moves: `still`, `animated`, or `unknown` when it cannot be read. A checker usually judges only the first image of an animated picture, and everybody sees the rest. When a page shows a picture exactly as it was sent, take only the ones that are `still`.

An answer with another shape throws `SCREENING_UNREADABLE_ANSWER`. Treat it like a checker that did not answer. A policy or a reading that cannot be used throws `SCREENING_INVALID_INPUT`.
