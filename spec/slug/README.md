# Slug compatibility

Addresses can outlive the system that generated them. Select a profile explicitly and store the result. A new default must never silently change old addresses.

Version 0.1.0 uses Unicode 17. Test the host runtime when a browser or engine changes its Unicode tables. The workspace check compares every Unicode scalar between ASCII anchors in all five profiles. The shared vectors also cover sequences, lengths and field boundaries.

## Normalization

Input is well-formed Unicode. Lowercase the whole string using locale-independent Unicode rules. Emit lowercase ASCII letters and digits, collapse each run of separators to a hyphen and remove edge separators, with the exceptions below. Ignored characters do not create a boundary. Whitespace follows ECMAScript, including U+FEFF and excluding U+0085. An empty result is valid.

| Profile | Treatment | Result for `---A_B.c Café--` |
| --- | --- | --- |
| compact | Only whitespace and hyphens separate. Ignore all other non-alphanumeric characters. | `abc-caf` |
| separated | Same as compact, with underscores also acting as separators. | `a-bc-caf` |
| identifier | Every character outside ASCII letters and digits separates. | `a-b-c-caf` |
| fold | Apply NFKD before lowercasing and trim whitespace before filtering. Keep underscores as letters and keep single edge hyphens. Ignore other punctuation. Whitespace and hyphens separate. | `-a_bc-cafe-` |
| international | Apply NFKD and remove all Unicode marks before lowercasing. Map the Greek and Cyrillic letters below. Remaining non-alphanumeric characters separate. | `a-b-c-cafe` |

The following mapping is applied after decomposition. A soft sign contributes no output. For example, `ё` decomposes to `е` and a mark, so its effective spelling is `e`. No additional transliteration is implied.

    а: 'a', б: 'b', в: 'v', г: 'g', ґ: 'g', д: 'd', ђ: 'dj', е: 'e',
    ё: 'yo', є: 'ye', ж: 'zh', з: 'z', ѕ: 'dz', и: 'i', і: 'i', ї: 'yi',
    й: 'y', ј: 'j', к: 'k', л: 'l', љ: 'lj', м: 'm', н: 'n', њ: 'nj',
    о: 'o', п: 'p', р: 'r', с: 's', т: 't', ћ: 'c', у: 'u', ў: 'u',
    ф: 'f', х: 'h', ц: 'ts', ч: 'ch', џ: 'dz', ш: 'sh', щ: 'sht', ъ: 'a',
    ы: 'y', ь: '', э: 'e', ю: 'yu', я: 'ya', α: 'a', β: 'v', γ: 'g',
    δ: 'd', ε: 'e', ζ: 'z', η: 'i', θ: 'th', ι: 'i', κ: 'k', λ: 'l',
    μ: 'm', ν: 'n', ξ: 'x', ο: 'o', π: 'p', ρ: 'r', σ: 's', ς: 's',
    τ: 't', υ: 'y', φ: 'f', χ: 'ch', ψ: 'ps', ω: 'o',

## Validation and truncation

For strict ASCII segments, return the first applicable violation in this order.

1. `too_short` or `too_long` against inclusive bounds counted in UTF-16 code units.
2. `character` for any character outside lowercase ASCII letters, digits and hyphens.
3. `edge` for a leading or trailing hyphen.
4. `repeated` for consecutive hyphens.

Return null for a match. Defaults are 1 and 9,007,199,254,740,991. Bounds must be positive safe integers in ascending order, with equality allowed. Truncation takes a strict slug or empty string, cuts to the positive maximum and discards a trailing hyphen. Invalid inputs, unknown profiles and invalid bounds fail with `VALIDATION_FAILED`.

## Stable label

Use FNV-1a starting at 2166136261. For each original Unicode scalar value, XOR the value into the accumulator and multiply by 16777619 modulo 2³². Emit seven lower-case base-36 digits, padding on the left with zeroes. Whitespace and normalization are caller decisions. This label does not guarantee uniqueness or secrecy.

[Shared examples](vectors/slug.json) cover normalization, validation, truncation and hashing.
