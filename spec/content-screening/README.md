# Content screening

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

## Scores

- A score is a whole number from 0 (certainly not) to 1000 (certainly).
- A probability `p` from 0 to 1 becomes `floor(p * 1000 + 0.5)`.
- The likelihoods `VERY_UNLIKELY`, `UNLIKELY`, `POSSIBLE`, `LIKELY` and `VERY_LIKELY` become 0, 250, 500, 750 and 1000. `UNKNOWN` was not judged.
- A model's `none`, `possible`, `likely` and `certain` become 0, 400, 700 and 1000. Its answer names every category and nothing else.
- When an answer scores a category more than once, the highest score counts.
- A category the checker did not judge is left out of the reading. A reading without any category is an unreadable answer.

## Decisions

A policy names the categories that matter, each with a review limit, a refusal limit or both. Limits go from 1 to 1000, and the review limit is the lower one. A score at the limit is over it. For each category the highest score of all readings counts. The first of these that applies is the outcome:

1. `refuse`: a category reached its refusal limit.
2. `unavailable`: a category was not judged by any checker.
3. `review`: a category reached its review limit.
4. `allow`.

The decision names the categories that led to it, in the order of the table above.

## Moving pictures

A PNG, JPEG, GIF or WebP picture is one of these:

- `animated`: a PNG with an `acTL` chunk, a GIF with a second image, or a WebP whose header announces an animation or that has an `ANIM` or `ANMF` chunk.
- `still`: exactly one image, read to the end. A JPEG is always still.
- `unknown`: anything else, a picture cut short included.

## Vectors

- `decisions.json`: a policy and readings, with the decision or the error code.
- `answers.json`: an answer of each kind, with the scores or the error code.
- `motion.json`: a picture in base64, with whether it moves.
- `judgement-schema.json` and `instructions.txt`: what a model is asked.
