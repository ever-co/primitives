# Pick quantities from open stock layers

Use `pickStockLayers(requested, available)` or `pick_stock_layers` for one outbound movement. Supply the available quantity of each open layer in consumption order. The caller chooses that order. For example, 15 units from two layers of 10 consume 10 and 5 in either order. The caller attaches those amounts to different receipts if it reverses the layers.

All quantities refer to a single unit. Use positive ASCII decimal strings with one to fourteen whole digits and optionally one to six digits after a decimal point. The integer part must have no leading zero unless it is zero. Reject a zero request or zero layer, signs, whitespace, exponents, partial numbers and excess digits, including extra trailing zeroes. A closed layer belongs outside the list. An empty list is valid.

Validate the entire list, even the unused tail. Return `STOCK_LAYERS_INVALID_INPUT` on any invalid quantity. For a JavaScript list require a dense array with own data elements. On a decoding failure, map the error to the same code in the host.

Take the smaller of the remaining request and the current layer. Return each taken quantity in `picks` at its original index. Stop adding picks as soon as the request is met. Do not combine equal quantities or include untouched layers. Return any unsatisfied quantity in `uncovered`. This is a valid result, including when there are no layers.

Compute in exact millionths. Write results in plain decimal form with no unnecessary trailing fractional zeroes. Use `0` for zero. Picks plus the uncovered amount equal the request. Every pick except possibly the last takes the layer in full. An uncovered amount implies every layer was exhausted.

Keep layer identifiers, valuation method, costs, provisional stock, approval and persistence with the caller. A plan neither authorizes a shortage nor commits a stock change. Both implementations use [the same cases](vectors/pick.json).
