# @ever-co/formula

Compile a restricted expression against a record schema. Evaluate the resulting tree with scoped values and an explicit business date. The library has no I/O and never executes input as JavaScript.

```ts
import { FormulaTypes as T, compileFormula, evaluateFormula, formulaValueToPlain } from '@ever-co/formula';

const schema = T.record({ subtotal: T.number });
const formula = compileFormula('round(subtotal * 1.2, 0.01)', { schema });
if (formula.ok) {
  const result = evaluateFormula(formula.value.ast, { subtotal: '12.30' }, { schema });
  if (result.ok) console.log(formulaValueToPlain(result.value)); // "14.76"
}
```

Check `ok` on both calls. Errors include stable codes and UTF-16 offsets. Treat source and records as private. Pass decimal amounts as strings. Convert results with `formulaValueToPlain` before JSON serialization.

Supply `today` as YYYY-MM-DD wherever a selected branch calls `today()`. Share one `createFormulaStepBudget` across a batch to cap its total work. The default allowance is per evaluation. Pass the same trusted function catalogue to both compilation and evaluation. Use `createFormulaFunctions` to extend it without replacing built-ins. Extensions must charge for additional work through the context. They run in the calling application and must be trusted.

Compile untrusted text locally. A serialized tree or token list is for transfer between trusted components. Recompile from source when it crosses a trust boundary. The caller controls record access and must authorize the final operation independently.

Form conditions reuse `@ever-co/rules` for ordered evaluation and `@ever-co/regex-safety` for pattern diagnostics. Supply an optional listener to receive refused patterns. Keep their contents private. See the [language contract](../../spec/formula/README.md).
