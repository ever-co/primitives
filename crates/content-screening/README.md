# ever-content-screening

Decide whether user content may be shown from the scores of any checker. A checker is whatever looks at the content: a moderation endpoint, a classifier you run yourself, a model that can see. This package calls none of them. It turns their answers into one scale and applies your limits.

```rust
use ever_content_screening::{Category, Limits, Modality, Outcome, Policy, decide, read_moderation};
use serde_json::json;

# fn main() -> Result<(), ever_content_screening::ScreeningError> {
let nudity = Limits { review: Some(300), refuse: Some(600) };
let policy = Policy::from([(Category::Sexual, nudity)]);

let answer = json!({ "results": [{
    "category_scores": { "sexual": 0.9 },
    "category_applied_input_types": { "sexual": ["text", "image"] }
}] });
let reading = read_moderation("endpoint", Modality::Image, &answer)?;

assert_eq!(decide(&policy, &[reading])?.outcome, Outcome::Refuse);
assert_eq!(decide(&policy, &[])?.outcome, Outcome::Unavailable);
# Ok(())
# }
```

A category that no checker judged is never taken as clean: the outcome is `unavailable`, and the content stays hidden until it was judged. A refusal stands even when another checker did not answer.

`read_motion` tells whether a PNG, JPEG, GIF or WebP picture moves. A checker usually judges only the first image of an animated picture, and everybody sees the rest. When a page shows a picture exactly as it was sent, take only the ones that are `Motion::Still`.

`read_moderation`, `read_likelihoods`, `read_labels` and `read_judgement` read the answers of the four kinds of checkers. The TypeScript package `@ever-co/content-screening` decides the same from the same [shared cases](../../spec/content-screening/README.md).
