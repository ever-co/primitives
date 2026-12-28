# JSON list budget

Choose a contiguous range from the beginning or end of a compact JSON array. For each value, supply the UTF-8 byte length of its complete JSON representation, including any quotes and escapes. The caller owns encoding. Measure the same bytes that will be written.

The range starts at zero for a head selection and ends at the item count for a tail selection. Its end index is exclusive. Keep the original order in either case. For a nonempty range of `n` items, charge two bytes for brackets, `n - 1` bytes for commas and the sum of the supplied lengths. Choose the most items possible within the inclusive byte ceiling. Never skip an item to include smaller ones beyond it.

Return no selection for an empty list or when even the first item on the chosen side cannot fit. A null ceiling requests the whole nonempty array. A zero ceiling permits no selection.

Each size must be a positive integer up to 9,007,199,254,740,991. A supplied ceiling must be an integer from zero through the same limit. Validate all inputs before selection, including items outside the result. Invalid input raises `JSON_LIST_INPUT_INVALID`. A whole array requested without a ceiling whose total exceeds the integer range raises `JSON_LIST_SIZE_OVERFLOW`. With a finite ceiling, stop at the largest fitting range without exceeding that ceiling during addition.

The [shared cases](vectors/ranges.json) use byte counts, so the same tests work with different JSON encoders. Sizes for a string containing one four-byte symbol include two quote bytes. An empty string has size two.
