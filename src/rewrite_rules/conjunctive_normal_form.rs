use super::negation_normal_form::negation_normal_form;
use std::collections::{HashSet, VecDeque};

#[derive(Clone, Copy, Eq, Hash, Ord, PartialEq, PartialOrd)]
struct Literal {
    symbol: char,
    negated: bool,
}

type Clause = VecDeque<Literal>;
type Clauses = VecDeque<Clause>;

// 順序を維持したまま小さい側を移動する。深い左右の連鎖も効率よく処理できる。
fn concatenate<T>(mut left: VecDeque<T>, mut right: VecDeque<T>) -> VecDeque<T> {
    if left.len() >= right.len() {
        left.append(&mut right);
        left
    } else {
        while let Some(item) = left.pop_back() {
            right.push_front(item);
        }
        right
    }
}

// OR の分配時に恒真の節を除き、
// リテラルと節の重複を取り除く。この処理がないと、
// 1変数の同値演算を繰り返すだけでも中間結果が巨大化する。
fn disjoin(left: &Clauses, right: &Clauses) -> Clauses {
    let mut product = VecDeque::new();
    let mut seen = HashSet::new();
    for left_clause in left {
        for right_clause in right {
            let mut clause = Clause::new();
            for literal in left_clause.iter().chain(right_clause) {
                if !clause.contains(literal) {
                    clause.push_back(*literal);
                }
            }
            // キーをソートして相反するリテラルを検出し、
            // 順序に依存せず重複を判定する。出力順は維持する。
            let mut key: Vec<Literal> = clause.iter().copied().collect();
            key.sort_unstable();
            let tautology = key
                .windows(2)
                .any(|pair| pair[0].symbol == pair[1].symbol && pair[0].negated != pair[1].negated);
            if !tautology && seen.insert(key) {
                product.push_back(clause);
            }
        }
    }
    // 空の論理積は真を表す。どちらかの入力が真の場合も同様である。
    product
}

// CNF は節の論理積であり、各節はリテラルの論理和である。
fn nnf_to_clauses(formula: &str) -> Option<Clauses> {
    let mut stack: Vec<Clauses> = Vec::new();
    for ch in formula.chars() {
        match ch {
            'A'..='Z' | '0' | '1' => {
                let literal = Literal {
                    symbol: ch,
                    negated: false,
                };
                stack.push(VecDeque::from([VecDeque::from([literal])]));
            }
            '!' => {
                let clauses = stack.last_mut()?;
                if clauses.len() != 1 || clauses[0].len() != 1 {
                    return None;
                }
                clauses[0][0].negated = !clauses[0][0].negated;
            }
            '&' => {
                let right = stack.pop()?;
                let left = stack.pop()?;
                stack.push(concatenate(left, right));
            }
            '|' => {
                let right = stack.pop()?;
                let left = stack.pop()?;
                // (AND_i L_i) OR (AND_j R_j) = AND_i,j (L_i OR R_j).
                stack.push(disjoin(&left, &right));
            }
            _ => return None,
        }
    }
    if stack.len() == 1 {
        stack.pop()
    } else {
        None
    }
}

fn write_cnf(clauses: &Clauses) -> String {
    let mut result = String::new();
    for clause in clauses {
        for literal in clause {
            result.push(literal.symbol);
            if literal.negated {
                result.push('!');
            }
        }
        for _ in 1..clause.len() {
            result.push('|');
        }
    }
    // 課題では、RPN 出力の末尾にすべての論理積をまとめる必要がある。
    for _ in 1..clauses.len() {
        result.push('&');
    }
    result
}

/// 全演算子を含む RPN 式を NNF、節のリストの順に変換し、CNF を返す。
pub fn conjunctive_normal_form(formula: &str) -> String {
    let nnf = negation_normal_form(formula);
    match nnf_to_clauses(&nnf) {
        Some(clauses) if clauses.is_empty() => {
            // 新しい変数を追加せず、正しい RPN の恒真式を返す。
            // 定数は既存の定数のみの入力に対応する場合に限って使用する。
            match formula.chars().find(char::is_ascii_uppercase) {
                Some(variable) => format!("{variable}{variable}!|"),
                None => "1".to_string(),
            }
        }
        Some(clauses) => write_cnf(&clauses),
        None => "Error: invalid formula".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // A、M、Z の全代入を変換処理とは独立して並列に評価し、
    // 要求される出力形式も確認する。
    fn cnf_truth_mask(formula: &str) -> u8 {
        let mut stack = Vec::<u8>::new();
        let mut previous = b' ';
        let mut conjunctions_started = false;
        for token in formula.bytes() {
            if conjunctions_started {
                assert_eq!(token, b'&', "CNF must end with all conjunctions: {formula}");
            }
            match token {
                b'A' => stack.push(0b11110000),
                b'M' => stack.push(0b11001100),
                b'Z' => stack.push(0b10101010),
                b'!' => {
                    assert!(
                        previous.is_ascii_uppercase(),
                        "Negation must follow a variable: {formula}"
                    );
                    let value = stack.pop().unwrap();
                    stack.push(!value);
                }
                b'&' | b'|' => {
                    let right = stack.pop().unwrap();
                    let left = stack.pop().unwrap();
                    stack.push(if token == b'&' {
                        left & right
                    } else {
                        left | right
                    });
                    conjunctions_started = token == b'&';
                }
                _ => panic!("Invalid CNF symbol in {formula}"),
            }
            previous = token;
        }
        assert_eq!(stack.len(), 1, "CNF must be valid RPN: {formula}");
        stack[0]
    }

    #[test]
    fn tautologies_and_contradictions_preserve_surrounding_operators() {
        for (formula, expected) in [
            ("ZZ!|", 0xff),
            ("ZZ!&", 0),
            ("ZZ!|A&", 0xf0),
            ("ZZ!|A|", 0xff),
            ("ZZ!&A&", 0),
            ("ZZ!&A|", 0xf0),
            ("AZZ!|&", 0xf0),
            ("AZZ!||", 0xff),
            ("AZZ!&&", 0),
            ("AZZ!&|", 0xf0),
            ("ZZ!|AA!&&", 0),
            ("ZZ!&AA!||", 0xff),
            ("ZZ!|AA!|&", 0xff),
            ("ZZ!&AA!&|", 0),
            ("ZZ!|A>", 0xf0),
            ("ZZ!&A>", 0xff),
            ("ZZ!|A=", 0xf0),
            ("ZZ!&A=", 0x0f),
            ("ZZ!|A^", 0x0f),
            ("ZZ!&A^", 0xf0),
            ("AZ|AZ!|&", 0xf0),
        ] {
            let output = conjunctive_normal_form(formula);
            assert_eq!(cnf_truth_mask(&output), expected, "{formula} -> {output}");
        }
        let sparse_tautology = conjunctive_normal_form("ZZ!|");
        assert!(sparse_tautology
            .bytes()
            .all(|token| matches!(token, b'Z' | b'!' | b'&' | b'|')));
    }

    #[test]
    fn repeated_equivalence_does_not_accumulate_redundant_clauses() {
        // まず小さいケースを確認する。旧実装では深さ4で62,607文字を返していた。
        // この不具合が再発した場合はここで失敗させ、
        // さらに大きくなる深さ5・6の分配処理を実行しないようにする。
        for depth in 4..=6 {
            let formula = format!("A{}", "A=".repeat(depth));
            let output = conjunctive_normal_form(&formula);
            let expected = if depth % 2 == 0 { 0xf0 } else { 0xff };
            assert_eq!(cnf_truth_mask(&output), expected, "{formula} -> {output}");
            assert!(
                output.len() <= 4,
                "Repeated equivalence must remain compact: {formula}, {} bytes",
                output.len()
            );
        }
    }

    #[test]
    fn repeated_xor_and_equivalence_keep_compact_cnf() {
        for operator in ['^', '='] {
            // 小さい式で簡約を確認してから、長い式へ進む。
            for repetitions in [4, 5, 8, 9, 199, 200] {
                let formula = format!("A{}", format!("A{operator}").repeat(repetitions));
                let expected = if repetitions % 2 == 0 {
                    0xf0
                } else if operator == '=' {
                    0xff
                } else {
                    0
                };
                for (input, mask) in [(formula.clone(), expected), (formula + "!", !expected)] {
                    let output = conjunctive_normal_form(&input);
                    assert!(output.len() <= 4, "{input} produced {} bytes", output.len());
                    assert_eq!(cnf_truth_mask(&output), mask, "{input} -> {output}");
                }
            }
        }
    }

    #[test]
    fn distribution_deduplicates_literals_and_reordered_clauses() {
        for (formula, expected, max_length) in [("AA&AA&|", 0xf0, 1), ("AM&MA&|", 0xc0, 7)] {
            let output = conjunctive_normal_form(formula);
            assert_eq!(cnf_truth_mask(&output), expected, "{formula} -> {output}");
            assert!(output.len() <= max_length, "Redundant clauses: {output}");
        }
    }

    #[test]
    fn all_small_formulas_match_independently_constructed_truth_masks() {
        // 式と期待値を真理値表の参照によって同時に構築し、
        // 元のパーサーや変換処理を再利用しない。
        fn binary_mask(left: u8, right: u8, table: u8) -> u8 {
            let mut result = 0;
            for row in 0..8 {
                let index = 2 * ((left >> row) & 1) + ((right >> row) & 1);
                result |= ((table >> index) & 1) << row;
            }
            result
        }
        let mut by_length = vec![
            Vec::<(String, u8)>::new(),
            vec![("A".into(), 0xf0), ("M".into(), 0xcc), ("Z".into(), 0xaa)],
        ];
        for length in 2..=7 {
            let mut next = Vec::new();
            for (formula, mask) in &by_length[length - 1] {
                next.push((format!("{formula}!"), !mask));
            }
            for left_length in 1..length - 1 {
                let right_length = length - 1 - left_length;
                for (left, left_mask) in &by_length[left_length] {
                    for (right, right_mask) in &by_length[right_length] {
                        for (operator, table) in [
                            ('&', 0b1000),
                            ('|', 0b1110),
                            ('^', 0b0110),
                            ('>', 0b1011),
                            ('=', 0b1001),
                        ] {
                            next.push((
                                format!("{left}{right}{operator}"),
                                binary_mask(*left_mask, *right_mask, table),
                            ));
                        }
                    }
                }
            }
            by_length.push(next);
        }
        assert_eq!(by_length.iter().map(Vec::len).sum::<usize>(), 80_571);
        for (formula, expected) in by_length.iter().flatten() {
            let output = conjunctive_normal_form(formula);
            assert_eq!(cnf_truth_mask(&output), *expected, "{formula} -> {output}");
            assert!(output
                .chars()
                .filter(char::is_ascii_uppercase)
                .all(|variable| formula.contains(variable)));
        }
    }

    #[test]
    fn test_deep_negations_and_binary_chains_do_not_overflow_the_stack() {
        let depth = 10_000;
        let negations = format!("A{}", "!".repeat(depth));
        assert_eq!(conjunctive_normal_form(&negations), "A");
        assert_eq!(conjunctive_normal_form(&(negations + "!")), "A!");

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
            for formula in [left_chain, right_chain.clone()] {
                let expected = if operator == '|' { "A" } else { &right_chain };
                assert_eq!(conjunctive_normal_form(&formula), expected);
                let negated = conjunctive_normal_form(&(formula + "!"));
                assert!(evaluate(&negated, &['A'], 0));
                assert!(!evaluate(&negated, &['A'], 1));
            }
        }
    }

    // 変換処理に依存しない別の論理式評価器で、式の意味を確認する。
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
    fn test_all_operators_distribution_and_cnf_shape() {
        let formulas = [
            "A", "Z", "A!!", "AB>", "AB=", "AB^", "AB>!", "AB=!", "AB^!", "AB&C|", "AB&CD&|",
            "ABCD&|&", "AB|CD|&", "AB>C^!", "AB=CD^>!", "AB^CD=^!",
        ];
        for formula in formulas {
            let result = conjunctive_normal_form(formula);
            let chars: Vec<char> = result.chars().collect();
            let mut conjunctions_started = false;
            for (index, &ch) in chars.iter().enumerate() {
                assert!(ch.is_ascii_uppercase() || matches!(ch, '!' | '&' | '|'));
                if ch == '!' {
                    assert!(index > 0 && chars[index - 1].is_ascii_uppercase());
                }
                if ch == '&' {
                    conjunctions_started = true;
                }
                if conjunctions_started {
                    assert_eq!(ch, '&', "all conjunctions must be at the end: {}", result);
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
    fn test_conjunctive_normal_form_ab_and_not() {
        // ¬(A ∧ B) → ¬A ∨ ¬B → RPN: "A!B!|"
        let input = "AB&!";
        let expected = "A!B!|";
        assert_eq!(conjunctive_normal_form(input), expected);
    }

    #[test]
    fn test_conjunctive_normal_form_ab_or_not() {
        // ¬(A ∨ B) → ¬A ∧ ¬B → RPN: "A!B!&"
        let input = "AB|!";
        let expected = "A!B!&";
        assert_eq!(conjunctive_normal_form(input), expected);
    }

    #[test]
    fn test_conjunctive_normal_form_ab_or_c_and() {
        // (A ∨ B) ∧ C は既に CNF → RPN: "AB|C&"
        let input = "AB|C&";
        let expected = "AB|C&";
        assert_eq!(conjunctive_normal_form(input), expected);
    }

    #[test]
    fn test_conjunctive_normal_form_ab_or_c_or_d() {
        // A ∨ B ∨ C ∨ D → RPN: "ABCD|||"
        let input = "AB|C|D|";
        let expected = "ABCD|||";
        assert_eq!(conjunctive_normal_form(input), expected);
    }

    #[test]
    fn test_conjunctive_normal_form_ab_and_c_and_d() {
        // A ∧ B ∧ C ∧ D → RPN: "ABCD&&&"
        let input = "AB&C&D&";
        let expected = "ABCD&&&";
        assert_eq!(conjunctive_normal_form(input), expected);
    }

    #[test]
    fn test_conjunctive_normal_form_ab_and_not_c_not_or() {
        // ¬(A ∧ B) ∨ ¬C → (¬A ∨ ¬B) ∨ ¬C → RPN: "A!B!C!||"
        let input = "AB&!C!|";
        let expected = "A!B!C!||";
        assert_eq!(conjunctive_normal_form(input), expected);
    }

    #[test]
    fn test_conjunctive_normal_form_ab_or_not_c_not_and() {
        // ¬(A ∨ B) ∧ ¬C → (¬A ∧ ¬B) ∧ ¬C → RPN: "A!B!C!&&"
        let input = "AB|!C!&";
        let expected = "A!B!C!&&";
        assert_eq!(conjunctive_normal_form(input), expected);
    }
}

// main 関数での手動テスト用出力例
// fn main() {
//     println!("--- Conjunctive Normal Form Conversion ---");
//     let formulas = [
//         ("AB&!", "A!B!|"),
//         ("AB|!", "A!B!&"),
//         ("AB|C&", "AB|C&"),
//         ("AB|C|D|", "ABCD|||"),
//         ("AB&C&D&", "ABCD&&&"),
//         ("AB&!C!|", "A!B!C!||"),
//         ("AB|!C!&", "A!B!C!&&"),
//     ];
//     for (input, expected) in formulas.iter() {
//         let cnf = conjunctive_normal_form(input);
//         println!("Input: {:<10} -> CNF: {:<12} (expected: {})", input, cnf, expected);
//     }
// }
