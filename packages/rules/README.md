# @ever-co/rules

Validate conditions before saving them, then evaluate one owner's rules against a context your host supplies. Choose the correct scope and check access to the owner before calling these functions.

```ts
import {
  evaluateRuleSet, validateRuleSet, type IRule,
  RuleOperator, RuleOwnerType, RuleScope, RuleValueType
} from '@ever-co/rules';

const rules: IRule[] = [{
  ownerType: RuleOwnerType.PRICE,
  ownerId: 'tier-1',
  scope: RuleScope.ITEM,
  attribute: 'item.total',
  operator: RuleOperator.GTE,
  valueType: RuleValueType.DECIMAL,
  value: '10.05',
  groupIndex: 0,
  priority: 0,
  isNegated: false
}];

const issues = validateRuleSet(rules);
if (issues.length === 0) {
  const trace = evaluateRuleSet(rules, { item: { total: '10.0500' } });
  // trace.matched is true and trace.matchedRules contains 'item.total'.
}
```

All active rows in a group must match. One matching group is enough. An empty set or a set with no active rows is unrestricted. A missing path or failed conversion always fails that row, including a negated one.

Use plain data with own properties. Keep decimal values as strings and pass calendar dates or timestamps with an explicit zone. The host chooses each item or order context, applies tenant isolation and bounds the size of the data. Use `createRuleEvaluator` to isolate caches and receive optional diagnostic events. A preview contains up to 64 UTF-16 units of author-supplied text. Treat it as sensitive and omit it from logs.

`@ever-co/money` compares decimal values. `@ever-co/regex-safety` screens case-sensitive whole-value patterns before compilation. A subject longer than 512 UTF-16 units fails conversion. Enforce an execution budget in the host.

[Behavior and portable cases](https://github.com/ever-co/primitives/tree/develop/spec/rules)
