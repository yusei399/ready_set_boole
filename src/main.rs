mod curve;
mod instructions;
mod rewrite_rules;

use crate::curve::{map, reverse_map};
use crate::instructions::adder::adder;
use crate::instructions::evaluation::eval_formula;
use crate::instructions::gray_code::gray_code;
use crate::instructions::multiplier::multiplier;
use crate::instructions::truth_table::print_truth_table;
use crate::rewrite_rules::conjunctive_normal_form::conjunctive_normal_form;
use crate::rewrite_rules::negation_normal_form::negation_normal_form;
use crate::rewrite_rules::powerset::powerset;
use crate::rewrite_rules::sat::sat;
use crate::rewrite_rules::set_evaluation::eval_set;
fn main() {
    println!("Adder");
    println!("{}", adder(1, 2));
    println!("{}", adder(4_000, 2_000));
    println!("{}", adder(4_0000, 2_0000));
    println!("{}", adder(4_00000, 2_00000));
    println!("----------------------------------");

    println!("Multiplier");
    println!("{}", multiplier(2, 3));
    println!("{}", multiplier(0, 3));
    println!("{}", multiplier(2, 0));
    println!("{}", multiplier(2, 1));
    println!("{}", multiplier(3, 1));
    println!("{}", multiplier(4_000, 2_000));
    println!("{}", multiplier(4_0000, 2_0000));
    println!("{}", multiplier(4_00000, 2_00000));
    println!("----------------------------------");

    println!("Gray Code");
    println!("{}", gray_code(0));
    println!("{}", gray_code(1));
    println!("{}", gray_code(2));
    println!("{}", gray_code(3));
    println!("{}", gray_code(4));
    println!("{}", gray_code(5));
    println!("{}", gray_code(6));
    println!("{}", gray_code(7));
    println!("{}", gray_code(8));

    println!("Evaluation");
    println!("Test literal values:");
    println!(
        "eval_formula(\"1\") = {} (expected: true)",
        eval_formula("1")
    );
    println!(
        "eval_formula(\"0\") = {} (expected: false)",
        eval_formula("0")
    );

    // 否定
    println!("Test negation:");
    println!(
        "eval_formula(\"1!\") = {} (expected: false)",
        eval_formula("1!")
    );
    println!(
        "eval_formula(\"0!\") = {} (expected: true)",
        eval_formula("0!")
    );

    // 論理積
    println!("Test AND:");
    println!(
        "eval_formula(\"10&\") = {} (expected: false)",
        eval_formula("10&")
    );
    println!(
        "eval_formula(\"11&\") = {} (expected: true)",
        eval_formula("11&")
    );
    println!(
        "eval_formula(\"00&\") = {} (expected: false)",
        eval_formula("00&")
    );

    // 論理和：正しい RPN 形式なら "01|" となる
    println!("Test OR:");
    println!(
        "eval_formula(\"01|\") = {} (expected: true)",
        eval_formula("01|")
    );
    println!(
        "eval_formula(\"00|\") = {} (expected: false)",
        eval_formula("00|")
    );
    println!(
        "eval_formula(\"11|\") = {} (expected: true)",
        eval_formula("11|")
    );
    println!(
        "eval_formula(\"10|\") = {} (expected: true)",
        eval_formula("10|")
    );

    // 排他的論理和
    println!("Test XOR:");
    println!(
        "eval_formula(\"10^\") = {} (expected: true)",
        eval_formula("10^")
    );
    println!(
        "eval_formula(\"11^\") = {} (expected: false)",
        eval_formula("11^")
    );
    println!(
        "eval_formula(\"00^\") = {} (expected: false)",
        eval_formula("00^")
    );

    // 含意
    println!("Test implication:");
    println!(
        "eval_formula(\"10>\") = {} (expected: false)",
        eval_formula("10>")
    );
    println!(
        "eval_formula(\"11>\") = {} (expected: true)",
        eval_formula("11>")
    );
    println!(
        "eval_formula(\"00>\") = {} (expected: true)",
        eval_formula("00>")
    );
    println!(
        "eval_formula(\"01>\") = {} (expected: true)",
        eval_formula("01>")
    );

    // 同値
    println!("Test equivalence:");
    println!(
        "eval_formula(\"11=\") = {} (expected: true)",
        eval_formula("11=")
    );
    println!(
        "eval_formula(\"10=\") = {} (expected: false)",
        eval_formula("10=")
    );
    println!(
        "eval_formula(\"00=\") = {} (expected: true)",
        eval_formula("00=")
    );

    // 複合式：RPN では "1011||=" となる
    println!("Test complex expression:");
    println!(
        "eval_formula(\"1011||=\") = {} (expected: true)",
        eval_formula("1011||=")
    );

    // 否定の入れ子
    println!("Test nested negation:");
    println!(
        "eval_formula(\"1!!\") = {} (expected: true)",
        eval_formula("1!!")
    );
    println!(
        "eval_formula(\"0!!\") = {} (expected: false)",
        eval_formula("0!!")
    );

    println!("Truth Table for expression \"A\":");
    print_truth_table("A");

    println!("Truth Table for expression \"AB|\" (A OR B):");
    print_truth_table("AB|");

    println!("Truth Table for expression \"AB&C|\" ((A AND B) OR C):");
    print_truth_table("AB&C|");

    println!("Truth Table for repeated variable \"AA&\":");
    print_truth_table("AA&");

    println!("Truth Table with sorted columns for \"BA>\":");
    print_truth_table("BA>");

    println!("--- Negation Normal Form Test in main() ---");

    let formulas = [
        ("AB&!", "A!B!|"),
        ("AB|!", "A!B!&"),
        ("AB>", "A!B|"),
        ("AB=", "AB&A!B!&|"),
        ("AB^", "AB|A!B!|&"),
        ("AB|C&!", "A!B!&C!|"),
    ];

    for (input, expected) in formulas.iter() {
        let nnf = negation_normal_form(input);
        println!(
            "Input: {:<8} -> NNF: {:<12} (one valid result: {})",
            input, nnf, expected
        );
    }
    println!("{}", negation_normal_form("AB&!"));
    // A!B!|
    println!("{}", negation_normal_form("AB|!"));
    // A!B!&
    println!("{}", negation_normal_form("AB>"));
    // A!B|
    println!("{}", negation_normal_form("AB="));
    // AB&A!B!&|
    println!("{}", negation_normal_form("AB|C&!"));
    // A!B!&C!|

    println!("--- Conjunctive Normal Form Conversion ---");
    let formulas = [
        ("AB&!", "A!B!|"),
        ("AB|!", "A!B!&"),
        ("AB|C&", "AB|C&"),
        ("AB|C|D|", "ABCD|||"),
        ("AB&C&D&", "ABCD&&&"),
        ("AB&!C!|", "A!B!C!||"),
        ("AB|!C!&", "A!B!C!&&"),
        ("AB>", "A!B|"),
        ("AB=", "A!B|AB!|&"),
        ("AB^", "AB|A!B!|&"),
        ("ABCD&|&", "ABC|BD|&&"),
    ];
    for (input, expected) in formulas.iter() {
        let cnf = conjunctive_normal_form(input);
        println!(
            "Input: {:<10} -> CNF: {:<12} (one valid result: {})",
            input, cnf, expected
        );
    }
    println!("{}", conjunctive_normal_form("AB&!"));
    // A!B!|
    println!("{}", conjunctive_normal_form("AB|!"));
    // A!B!&
    println!("{}", conjunctive_normal_form("AB|C&"));
    // AB|C&
    println!("{}", conjunctive_normal_form("AB|C|D|"));
    // ABCD|||
    println!("{}", conjunctive_normal_form("AB&C&D&"));
    // ABCD&&&
    println!("{}", conjunctive_normal_form("AB&!C!|"));
    // A!B!C!||
    println!("{}", conjunctive_normal_form("AB|!C!&"));
    // A!B!C!&&

    println!("--- SAT Tests from main ---");
    println!("sat(\"1\") = {} (expected: true)", sat("1"));
    println!("sat(\"0\") = {} (expected: false)", sat("0"));
    println!("sat(\"1!\") = {} (expected: false)", sat("1!"));
    println!("sat(\"0!\") = {} (expected: true)", sat("0!"));
    println!("{}", sat("AB|"));
    // true
    println!("{}", sat("AB&"));
    // true
    println!("{}", sat("AA!&"));
    // false
    println!("{}", sat("AA^"));
    // false
    println!("sat(\"A!\") = {} (expected: true)", sat("A!"));
    println!("sat(\"AB^\") = {} (expected: true)", sat("AB^"));
    println!("sat(\"A!A=\") = {} (expected: false)", sat("A!A="));
    println!("sat(\"A!A!>!\") = {} (expected: false)", sat("A!A!>!"));

    println!("--- Powerset Tests in main() ---");

    let test_sets = vec![vec![], vec![1], vec![1, 2], vec![1, 2, 3]];

    for set in test_sets {
        println!("Input set: {:?}", set);
        let pset = powerset(set.clone());
        println!("Powerset: {:?}", pset);
        println!("-----------------------");
    }

    println!("--- eval_set Tests in main() ---");

    // テスト1：積集合
    let sets1 = vec![vec![0, 1, 2], vec![0, 3, 4]];
    let result1 = eval_set("AB&", sets1.clone());
    println!(
        "Formula: \"AB&\", Sets: {:?} => Result: {:?}",
        sets1, result1
    );

    // テスト2：和集合
    let sets2 = vec![vec![0, 1, 2], vec![3, 4, 5]];
    let result2 = eval_set("AB|", sets2.clone());
    println!(
        "Formula: \"AB|\", Sets: {:?} => Result: {:?}",
        sets2, result2
    );

    // テスト3：A = [0,1,2] の補集合
    let sets3 = vec![vec![0, 1, 2]];
    let result3 = eval_set("A!", sets3.clone());
    println!(
        "Formula: \"A!\", Sets: {:?} => Result (length={}): {:?}",
        sets3,
        result3.len(),
        result3
    );

    // 全体集合 U は A と B の和集合。各式は両方の入力集合を使用する。
    let sets4 = vec![vec![0, 1], vec![1, 2]];
    for (formula, expected) in [
        ("AB^", vec![0, 2]),
        ("AB=", vec![1]),
        ("A!B>", vec![0, 1, 2]),
    ] {
        let result = eval_set(formula, sets4.clone());
        println!(
            "Formula: {:?}, Sets: {:?} => Result: {:?} (expected: {:?})",
            formula, sets4, result, expected
        );
    }

    println!("--- Curve and inverse function ---");
    for (x, y) in [(0, 0), (1, 2), (u16::MAX, u16::MAX)] {
        let n = map(x, y);
        println!("map({x}, {y}) = {n}");
        println!("reverse_map({n}) = {:?}", reverse_map(n));
    }
}
