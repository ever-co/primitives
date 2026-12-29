# ever-stock-layers

Plan a stock issue from an ordered list of open quantities. Use up to fourteen whole and six fractional digits. The caller chooses the layer order, identifies the receipts and decides how to handle any uncovered amount.

```rust
use ever_stock_layers::pick_stock_layers;

let plan = pick_stock_layers("3.01", &["1.5".into(), "1.50".into()])?;
assert_eq!(plan.picks, ["1.5", "1.5"]);
assert_eq!(plan.uncovered, "0.01");
# Ok::<(), ever_stock_layers::StockLayerError>(())
```

See the [shared specification](../../spec/stock-layers/README.md) for validation and ordering.
