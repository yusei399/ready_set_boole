#[derive(Clone, Copy, PartialEq, Eq)]
enum Node {
    Variable(char),
    Constant(bool),
    Not(usize),
    Binary {
        operator: char,
        left: usize,
        right: usize,
    },
}

// 同じ項の XOR・同値と定数の演算を、NNF の展開前に簡約する。
fn binary_node(operator: char, left: usize, right: usize, nodes: &[Node]) -> Node {
    let lhs = nodes[left];
    let rhs = nodes[right];
    if matches!(operator, '^' | '=') && lhs == rhs {
        return Node::Constant(operator == '=');
    }
    match (operator, lhs, rhs) {
        ('&', Node::Constant(false), _) | ('&', _, Node::Constant(false)) => Node::Constant(false),
        ('|', Node::Constant(true), _)
        | ('|', _, Node::Constant(true))
        | ('>', Node::Constant(false), _)
        | ('>', _, Node::Constant(true)) => Node::Constant(true),
        ('&', Node::Constant(true), _)
        | ('|', Node::Constant(false), _)
        | ('>', Node::Constant(true), _)
        | ('^', Node::Constant(false), _)
        | ('=', Node::Constant(true), _) => rhs,
        ('&', _, Node::Constant(true))
        | ('|', _, Node::Constant(false))
        | ('^', _, Node::Constant(false))
        | ('=', _, Node::Constant(true)) => lhs,
        ('^', Node::Constant(true), _) | ('=', Node::Constant(false), _) => {
            negate_node(right, nodes)
        }
        ('>', _, Node::Constant(false))
        | ('^', _, Node::Constant(true))
        | ('=', _, Node::Constant(false)) => negate_node(left, nodes),
        _ => Node::Binary {
            operator,
            left,
            right,
        },
    }
}

fn negate_node(child: usize, nodes: &[Node]) -> Node {
    match nodes[child] {
        Node::Constant(value) => Node::Constant(!value),
        Node::Not(grandchild) => nodes[grandchild],
        _ => Node::Not(child),
    }
}

// 子ノードをインデックスで管理し、深い式の解析や破棄でコールスタックを消費しないようにする。
fn parse_rpn(formula: &str) -> Option<(Vec<Node>, usize)> {
    let mut nodes = Vec::new();
    let mut stack = Vec::new();
    for ch in formula.chars() {
        let node = match ch {
            'A'..='Z' => Node::Variable(ch),
            '0' | '1' => Node::Constant(ch == '1'),
            '!' => negate_node(stack.pop()?, &nodes),
            '&' | '|' | '^' | '>' | '=' => {
                let right = stack.pop()?;
                let left = stack.pop()?;
                binary_node(ch, left, right, &nodes)
            }
            _ => return None,
        };
        nodes.push(node);
        stack.push(nodes.len() - 1);
    }
    if stack.len() == 1 {
        Some((nodes, stack.pop()?))
    } else {
        None
    }
}

enum Task {
    Visit(usize, bool),
    Emit(char),
}

// 部分木を複製して再帰的に変換する代わりに、否定の有無を引き継ぐ。
fn write_nnf(nodes: &[Node], root: usize) -> String {
    let mut result = String::new();
    let variable = nodes.iter().find_map(|node| match node {
        Node::Variable(symbol) => Some(*symbol),
        _ => None,
    });
    let mut tasks = vec![Task::Visit(root, false)];
    while let Some(task) = tasks.pop() {
        match task {
            Task::Emit(operator) => result.push(operator),
            Task::Visit(index, negated) => match nodes[index] {
                Node::Variable(variable) => {
                    result.push(variable);
                    if negated {
                        result.push('!');
                    }
                }
                Node::Constant(value) => {
                    let value = value != negated;
                    if let Some(symbol) = variable {
                        // 簡約で得た定数も、入力の変数と !・&・| だけで表す。
                        result.push(symbol);
                        result.push(symbol);
                        result.push('!');
                        result.push(if value { '|' } else { '&' });
                    } else {
                        result.push(if value { '1' } else { '0' });
                    }
                }
                Node::Not(child) => tasks.push(Task::Visit(child, !negated)),
                Node::Binary {
                    operator,
                    left,
                    right,
                } => match operator {
                    '&' | '|' => {
                        let output_operator = if negated {
                            if operator == '&' {
                                '|'
                            } else {
                                '&'
                            }
                        } else {
                            operator
                        };
                        // タスクスタックは後入れ先出しなので、左、右、演算子の順に処理する。
                        tasks.push(Task::Emit(output_operator));
                        tasks.push(Task::Visit(right, negated));
                        tasks.push(Task::Visit(left, negated));
                    }
                    '>' => {
                        // A > B = !A | B。これを否定すると A & !B になる。
                        tasks.push(Task::Emit(if negated { '&' } else { '|' }));
                        tasks.push(Task::Visit(right, negated));
                        tasks.push(Task::Visit(left, !negated));
                    }
                    '^' | '=' => {
                        // 排他的論理和： (A | B) & (!A | !B)。
                        // 同値： (A & B) | (!A & !B)。
                        // 否定時はド・モルガンの法則により演算子と各項の否定の有無を反転する。
                        let inner = if (operator == '=') != negated {
                            '&'
                        } else {
                            '|'
                        };
                        let outer = if inner == '&' { '|' } else { '&' };
                        tasks.push(Task::Emit(outer));
                        tasks.push(Task::Emit(inner));
                        tasks.push(Task::Visit(right, !negated));
                        tasks.push(Task::Visit(left, !negated));
                        tasks.push(Task::Emit(inner));
                        tasks.push(Task::Visit(right, negated));
                        tasks.push(Task::Visit(left, negated));
                    }
                    _ => unreachable!(),
                },
            },
        }
    }
    result
}

/// RPN 式を NNF に変換する。深い式も明示的なスタックで処理する。
pub fn negation_normal_form(formula: &str) -> String {
    match parse_rpn(formula) {
        Some((nodes, root)) => write_nnf(&nodes, root),
        None => "Error: invalid formula".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_xor_and_equivalence_stay_compact() {
        for operator in ['^', '='] {
            // 小さい式から確認し、簡約が失われても巨大な展開に進む前に失敗させる。
            for repetitions in [4, 5, 8, 9, 199, 200] {
                let formula = format!("A{}", format!("A{operator}").repeat(repetitions));
                for input in [formula.clone(), formula + "!"] {
                    let result = negation_normal_form(&input);
                    assert!(result.len() <= 4, "{input} produced {} bytes", result.len());
                    for values in 0..2 {
                        assert_eq!(
                            evaluate(&result, &['A'], values),
                            evaluate(&input, &['A'], values),
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn folded_constants_preserve_operand_order_and_output_symbols() {
        for constant in ["AA^", "AA="] {
            for operator in ['&', '|', '^', '>', '='] {
                for formula in [
                    format!("{constant}B{operator}"),
                    format!("B{constant}{operator}"),
                ] {
                    for input in [formula.clone(), formula + "!"] {
                        let result = negation_normal_form(&input);
                        for (index, symbol) in result.bytes().enumerate() {
                            assert!(matches!(symbol, b'A' | b'B' | b'!' | b'&' | b'|'));
                            if symbol == b'!' {
                                assert!(
                                    index > 0 && result.as_bytes()[index - 1].is_ascii_uppercase()
                                );
                            }
                        }
                        for values in 0..4 {
                            assert_eq!(
                                evaluate(&result, &['A', 'B'], values),
                                evaluate(&input, &['A', 'B'], values),
                                "{input} -> {result} with assignment {values}",
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn test_deep_negations_and_binary_chains_do_not_overflow_the_stack() {
        let depth = 10_000;
        let negations = format!("A{}", "!".repeat(depth));
        assert_eq!(negation_normal_form(&negations), "A");
        assert_eq!(negation_normal_form(&(negations + "!")), "A!");

        for operator in ['&', '|'] {
            let mut left_chain = String::from("A");
            for _ in 1..depth {
                left_chain.push('A');
                left_chain.push(operator);
            }
            let right_chain = format!(
                "{}{}",
                "A".repeat(depth),
                operator.to_string().repeat(depth - 1),
            );
            for formula in [left_chain, right_chain] {
                assert_eq!(negation_normal_form(&formula), formula);
                let negated = negation_normal_form(&(formula + "!"));
                assert!(evaluate(&negated, &['A'], 0));
                assert!(!evaluate(&negated, &['A'], 1));
            }
        }
    }

    // AST の変換処理とは独立して、元の式と変換後の式を評価する。
    fn evaluate(formula: &str, variables: &[char], values: usize) -> bool {
        let mut stack = Vec::new();
        for ch in formula.chars() {
            match ch {
                'A'..='Z' => {
                    let index = variables
                        .iter()
                        .position(|&variable| variable == ch)
                        .unwrap();
                    stack.push(values & (1 << index) != 0);
                }
                '!' => {
                    let value = stack.pop().unwrap();
                    stack.push(!value);
                }
                '&' | '|' | '^' | '>' | '=' => {
                    let right = stack.pop().unwrap();
                    let left = stack.pop().unwrap();
                    stack.push(match ch {
                        '&' => left && right,
                        '|' => left || right,
                        '^' => left != right,
                        '>' => !left || right,
                        '=' => left == right,
                        _ => unreachable!(),
                    });
                }
                _ => panic!("invalid output symbol: {}", ch),
            }
        }
        assert_eq!(stack.len(), 1, "invalid RPN: {}", formula);
        stack[0]
    }

    #[test]
    fn test_all_operators_preserve_truth_values_and_nnf_shape() {
        let formulas = [
            "A", "Z", "A!!", "A!!!", "AB^", "AB^!", "AB>!", "AB=!", "A!B!>!", "AB^C>", "AB>C^!",
            "AB=CD^>!", "AB^CD=^!", "AB>CD>&!", "AB^CD^=",
        ];
        for formula in formulas {
            let result = negation_normal_form(formula);
            let chars: Vec<char> = result.chars().collect();
            for (index, &ch) in chars.iter().enumerate() {
                assert!(ch.is_ascii_uppercase() || matches!(ch, '!' | '&' | '|'));
                if ch == '!' {
                    assert!(index > 0 && chars[index - 1].is_ascii_uppercase());
                }
            }
            let mut variables: Vec<char> =
                formula.chars().filter(char::is_ascii_uppercase).collect();
            variables.sort_unstable();
            variables.dedup();
            for values in 0..(1 << variables.len()) {
                assert_eq!(
                    evaluate(formula, &variables, values),
                    evaluate(&result, &variables, values),
                    "{} -> {} with assignment {}",
                    formula,
                    result,
                    values,
                );
            }
        }
    }

    #[test]
    fn test_negation_normal_form_ab_and_not() {
        // AB&! なら ¬(A ∧ B) → 期待値例として "A!B!|"
        let input = "AB&!";
        let expected = "A!B!|";
        assert_eq!(negation_normal_form(input), expected);
    }

    #[test]
    fn test_negation_normal_form_ab_or_not() {
        // AB|! なら ¬(A ∨ B) → 期待値例として "A!B!&"
        let input = "AB|!";
        let expected = "A!B!&";
        assert_eq!(negation_normal_form(input), expected);
    }

    #[test]
    fn test_negation_normal_form_ab_implication() {
        // AB> は A ⇒ B, 期待値例として "A!B|"
        let input = "AB>";
        let expected = "A!B|";
        assert_eq!(negation_normal_form(input), expected);
    }

    #[test]
    fn test_negation_normal_form_ab_equivalence() {
        // AB= は A ⇔ B, 期待値例として "AB&A!B!&|"
        let input = "AB=";
        let expected = "AB&A!B!&|";
        assert_eq!(negation_normal_form(input), expected);
    }

    #[test]
    fn test_negation_normal_form_complex() {
        // AB|C&! なら ¬((A ∨ B) ∧ C) → 期待値例として "A!B!&C!|"
        let input = "AB|C&!";
        let expected = "A!B!&C!|";
        assert_eq!(negation_normal_form(input), expected);
    }
}
