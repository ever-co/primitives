// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 Ever Co. LTD

use crate::{Budget, Checked, Diagnostic, Span, Val, calendar, number, ops, parser::Expr, value};
use serde_json::Value;

enum Action {
    Visit(usize),
    Apply(usize),
    Logical(usize),
    Select(usize, usize),
    Coalesce(usize, usize),
    Custom(usize, Vec<Option<Val>>, Option<usize>),
}

type Answer = Result<Val, Diagnostic>;
impl Checked {
    /// Evaluate only selected branches. Both stacks live on the heap even for very long chains.
    pub fn evaluate(&self, record: &Value, today: Option<&str>, budget: &mut Budget) -> Answer {
        let day =
            match today {
                Some(s) => Some(calendar::parse_date(s).ok_or_else(|| {
                    Diagnostic::new("INVALID_ARGUMENT", Span { start: 0, end: 0 })
                })?),
                None => None,
            };
        let mut actions = vec![Action::Visit(self.tree.root)];
        let mut stack = Vec::<Val>::new();
        let nodes = &self.tree.nodes;
        while let Some(action) = actions.pop() {
            match action {
                Action::Visit(id) => {
                    let node = &nodes[id];
                    let error = |code| Diagnostic::new(code, node.position);
                    budget.spend(1).map_err(error)?;
                    let value = match &node.kind {
                        Expr::Null => Val::Null,
                        Expr::Text(s) => Val::Text(s.clone()),
                        Expr::Boolean(b) => Val::Boolean(*b),
                        Expr::Number(digits, percent) => {
                            let n = number::parse(digits)
                                .ok_or_else(|| error("NUMBER_OUT_OF_RANGE"))?;
                            let decimal = if *percent {
                                let raw = number::units(n.units().clone(), n.scale() + 2)
                                    .map_err(error)?;
                                number::fit(raw).map_err(error)?
                            } else {
                                n
                            };
                            Val::Number(decimal)
                        }
                        Expr::Path(segments) => {
                            value::read_path(&self.schema, record, segments, budget, node.position)?
                        }
                        Expr::Unary(_, child) => {
                            actions.push(Action::Apply(id));
                            actions.push(Action::Visit(*child));
                            continue;
                        }
                        Expr::Binary(op, left, right) => {
                            if matches!(op.as_str(), "and" | "or") {
                                actions.push(Action::Logical(id));
                            } else {
                                actions.push(Action::Apply(id));
                                actions.push(Action::Visit(*right));
                            }
                            actions.push(Action::Visit(*left));
                            continue;
                        }
                        Expr::Call(name, args) => {
                            match name.as_str() {
                                "if" => {
                                    actions.push(Action::Select(args[1], args[2]));
                                    actions.push(Action::Visit(args[0]));
                                }
                                "coalesce" => {
                                    actions.push(Action::Coalesce(id, 1));
                                    actions.push(Action::Visit(args[0]));
                                }
                                _ if self.functions.get(name).is_some() => {
                                    actions.push(Action::Custom(id, vec![None; args.len()], None));
                                }
                                _ => {
                                    actions.push(Action::Apply(id));
                                    actions.extend(args.iter().rev().copied().map(Action::Visit));
                                }
                            }
                            continue;
                        }
                    };
                    stack.push(value);
                }
                Action::Select(yes, no) => {
                    let chosen = if stack.pop() == Some(Val::Boolean(true)) {
                        yes
                    } else {
                        no
                    };
                    actions.push(Action::Visit(chosen));
                }
                Action::Logical(id) => {
                    if let Expr::Binary(op, _, right) = &nodes[id].kind
                        && stack.last() != Some(&Val::Boolean(op == "or"))
                    {
                        actions.push(Action::Apply(id));
                        actions.push(Action::Visit(*right));
                    }
                }
                Action::Coalesce(id, i) => {
                    if let Expr::Call(_, args) = &nodes[id].kind
                        && stack.last() == Some(&Val::Null)
                        && i < args.len()
                    {
                        stack.pop();
                        actions.push(Action::Coalesce(id, i + 1));
                        actions.push(Action::Visit(args[i]));
                    }
                }
                Action::Custom(id, mut arguments, pending) => {
                    let node = &nodes[id];
                    let error = |code| Diagnostic::new(code, node.position);
                    let failed = || error("FUNCTION_FAILED");
                    let Expr::Call(name, args) = &node.kind else {
                        return Err(failed());
                    };
                    let function = self.functions.get(name).ok_or_else(failed)?;
                    if let Some(index) = pending {
                        arguments[index] = Some(stack.pop().ok_or_else(failed)?);
                    }
                    match function.step(&arguments, day, budget).map_err(error)? {
                        crate::Step::Read(index) => {
                            if !matches!(arguments.get(index), Some(None)) {
                                return Err(failed());
                            }
                            actions.push(Action::Custom(id, arguments, Some(index)));
                            actions.push(Action::Visit(args[index]));
                        }
                        crate::Step::Return(result) => {
                            stack.push(
                                crate::extension::fit(result, &self.types[id], budget, 0)
                                    .map_err(error)?,
                            );
                        }
                    }
                }
                Action::Apply(id) => {
                    let node = &nodes[id];
                    let error = |code| Diagnostic::new(code, node.position);
                    let ty = &self.types[id];
                    let bad = || error("INVALID_ARGUMENT");
                    let result = match &node.kind {
                        Expr::Unary(op, _) => ops::unary(op, stack.pop().ok_or_else(bad)?),
                        Expr::Binary(op, _, _) => {
                            let right = stack.pop().ok_or_else(bad)?;
                            let left = stack.pop().ok_or_else(bad)?;
                            ops::binary(op, left, right, ty, budget)
                        }
                        Expr::Call(name, args) => {
                            let from = stack.len().checked_sub(args.len()).ok_or_else(bad)?;
                            let result = ops::call(name, &stack[from..], ty, day, budget);
                            stack.truncate(from);
                            result
                        }
                        _ => return Err(bad()),
                    };
                    stack.push(result.map_err(error)?);
                }
            }
        }
        stack
            .pop()
            .ok_or_else(|| Diagnostic::new("INVALID_ARGUMENT", nodes[self.tree.root].position))
    }

    /// Return false for a missing answer, and a typed failure for a non-boolean answer.
    pub fn condition(
        &self,
        record: &Value,
        today: Option<&str>,
        budget: &mut Budget,
    ) -> Result<bool, Diagnostic> {
        match self.evaluate(record, today, budget)? {
            Val::Boolean(b) => Ok(b),
            Val::Null => Ok(false),
            _ => Err(Diagnostic::new(
                "TYPE_MISMATCH",
                self.tree.nodes[self.tree.root].position,
            )),
        }
    }
}
