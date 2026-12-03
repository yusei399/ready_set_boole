pub fn eval_formula(formula: &str) -> bool {
    let mut stack = Vec::new();

    for token in formula.chars() {
        match token {
            '0' => stack.push(false),
            '1' => stack.push(true),
            '!' => {
                if let Some(operand) = stack.pop() {
                    stack.push(!operand);
                } else {
                    return false;
                }
            }
            '|' => {
                if stack.len() < 2 {
                    return false;
                }
                let operand2 = stack.pop().unwrap();
                let operand1 = stack.pop().unwrap();
                stack.push(operand1 || operand2);
            }
            '&' => {
                if stack.len() < 2 {
                    return false;
                }
                let operand2 = stack.pop().unwrap();
                let operand1 = stack.pop().unwrap();
                stack.push(operand1 && operand2);
            }
            '>' => {
                if stack.len() < 2 {
                    return false;
                }
                let operand2 = stack.pop().unwrap();
                let operand1 = stack.pop().unwrap();
                stack.push(!operand1 || operand2);
            }
            '=' => {
                if stack.len() < 2 {
                    return false;
                }
                let operand2 = stack.pop().unwrap();
                let operand1 = stack.pop().unwrap();
                stack.push(operand1 == operand2);
            }
            '^' => {
                if stack.len() < 2 {
                    return false;
                }
                let operand2 = stack.pop().unwrap();
                let operand1 = stack.pop().unwrap();
                stack.push(operand1 != operand2);
            }
            _ => {
                return false;
            }
        }
    }
    if stack.len() == 1 {
        stack.pop().unwrap()
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_literal_values() {
        // 単一の値
        assert_eq!(eval_formula("1"), true);
        assert_eq!(eval_formula("0"), false);
    }

    #[test]
    fn test_negation() {
        // 単純な否定
        assert_eq!(eval_formula("1!"), false);
        assert_eq!(eval_formula("0!"), true);
    }

    #[test]
    fn test_and() {
        // 論理積 (AND)
        assert_eq!(eval_formula("10&"), false); // 1 と 0 の論理積
        assert_eq!(eval_formula("11&"), true); // 1 と 1 の論理積
        assert_eq!(eval_formula("00&"), false); // 0 と 0 の論理積
    }

    #[test]
    fn test_or() {
        // 論理和 (OR)
        assert_eq!(eval_formula("10|"), true); // 1 と 0 の論理和
        assert_eq!(eval_formula("00|"), false); // 0 と 0 の論理和
        assert_eq!(eval_formula("11|"), true); // 1 と 1 の論理和
    }

    #[test]
    fn test_xor() {
        // 排他的論理和 (XOR)
        assert_eq!(eval_formula("10^"), true); // 1 と 0 の排他的論理和
        assert_eq!(eval_formula("11^"), false); // 1 と 1 の排他的論理和
        assert_eq!(eval_formula("00^"), false); // 0 と 0 の排他的論理和
    }

    #[test]
    fn test_implication() {
        // 含意 (>)
        // A > B は「¬A ∨ B」として評価
        assert_eq!(eval_formula("10>"), false); // 1 から 0 への含意 → false
        assert_eq!(eval_formula("11>"), true); // 1 から 1 への含意 → true
        assert_eq!(eval_formula("00>"), true); // 0 から 0 への含意 → true
        assert_eq!(eval_formula("01>"), true); // 0 から 1 への含意 → true
    }

    #[test]
    fn test_equivalence() {
        // 同値 (=)
        assert_eq!(eval_formula("11="), true); // 1 と 1 は同値
        assert_eq!(eval_formula("10="), false); // 1 と 0 は同値ではない
        assert_eq!(eval_formula("00="), true); // 0 と 0 は同値
    }

    #[test]
    fn test_complex_expression() {
        // 複合的な式：例として "1011||=" のテスト
        // 1 0 1 1 | | = → 1 = (0 ∨ (1 ∨ 1)) → true = true → true
        assert_eq!(eval_formula("1011||="), true);
    }

    #[test]
    fn test_nested_negation() {
        // 否定の入れ子
        // 式: "1!!" は、1 を2回否定して元に戻るはず
        assert_eq!(eval_formula("1!!"), true);
        // 式: "0!!" も同様
        assert_eq!(eval_formula("0!!"), false);
    }

    #[test]
    fn every_binary_operator_matches_its_truth_table() {
        let operators = [
            ('&', [false, false, false, true]),
            ('|', [false, true, true, true]),
            ('^', [false, true, true, false]),
            ('>', [true, true, false, true]),
            ('=', [true, false, false, true]),
        ];
        for (operator, expected) in operators {
            for left in 0..=1 {
                for right in 0..=1 {
                    let formula = format!("{left}{right}{operator}");
                    assert_eq!(
                        eval_formula(&formula),
                        expected[2 * left + right],
                        "{formula}"
                    );
                }
            }
        }
    }

    #[test]
    fn evaluates_long_valid_formula_without_recursive_stack_growth() {
        let formula = "1".repeat(10_000) + &"&".repeat(9_999);
        assert!(eval_formula(&formula));
    }
}

// fn main() {
//     // サンプルとしていくつかの結果を表示
//     println!("eval_formula(\"10&\") = {}", eval_formula("10&")); // false
//     println!("eval_formula(\"10|\") = {}", eval_formula("10|")); // true
//     println!("eval_formula(\"1011||=\") = {}", eval_formula("1011||=")); // true
// }
