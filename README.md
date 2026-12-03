# Ready, Set, Boole!

42 のブール代数・集合論の課題（Subject v2.1）を Rust で実装するプロジェクト。

- Mandatory: ex00〜ex09
- Bonus: ex10〜ex11

## 実行方法

```bash
git clone https://github.com/yusei399/ready_set_boole.git
cd ready_set_boole
cargo test --locked
cargo run --release --locked
```

Makefile からもテストと実行ができる。

```bash
make test
make run
```

`cargo run` で `src/main.rs` にある全課題のサンプルを実行する。入力を変える場合は `src/main.rs` の関数呼び出しを編集する。コマンドライン引数には対応していない。

以下の `cargo test` コマンドは課題ごとのテストを実行する。Rust のコードブロックは各関数の使用例。

## Mandatory

### ex00 — Adder（加算）

ビット演算で2つの `u32` の和を求める。

XOR で繰り上がりなしの和を計算し、AND と左シフトで繰り上がりを計算する。繰り上がりが0になるまで繰り返す。結果は32ビットに収め、あふれた桁は切り捨てる。

```bash
cargo test --locked instructions::adder::tests -- --nocapture
```

```rust
assert_eq!(adder(1, 2), 3);
assert_eq!(adder(4000, 2000), 6000);
assert_eq!(adder(0, 0), 0);
assert_eq!(adder(255, 1), 256);
assert_eq!(adder(u32::MAX, 1), 0); // 32ビットの桁あふれ
```

`u32` では最大32回で終了する。ビット幅を w とすると反復回数は O(w)、補助空間は O(1)。

### ex01 — Multiplier（乗算）

ビットシフトと ex00 の `adder` で2つの `u32` の積を求める。

乗数の最下位ビットが1なら被乗数を加える。被乗数を左シフト、乗数を右シフトして繰り返す。例えば 2×3 は 2+4 で求める。加算と同じく、結果は32ビットに収める。

```bash
cargo test --locked instructions::multiplier::tests -- --nocapture
```

```rust
assert_eq!(multiplier(2, 3), 6);
assert_eq!(multiplier(0, 3), 0);
assert_eq!(multiplier(3, 1), 3);
assert_eq!(multiplier(4000, 2000), 8_000_000);
assert_eq!(multiplier(65535, 65535), 4_294_836_225);
```

`u32` では外側のループと `adder` の反復はいずれも最大32回で、時間・補助空間は O(1)。

### ex02 — Gray code（グレイコード）

整数をグレイコードへ変換する。連続する整数を変換すると、隣り合う符号は1ビットだけ異なる。

`n ^ (n >> 1)` で、元の値と1ビット右にずらした値の XOR を取る。

```bash
cargo test --locked instructions::gray_code::tests -- --nocapture
```

```rust
for n in 0..=8 {
    println!("{} -> {}", n, gray_code(n));
}
```

```text
0 -> 0
1 -> 1
2 -> 3
3 -> 2
4 -> 6
5 -> 7
6 -> 5
7 -> 4
8 -> 12
```

### ex03 — Boolean evaluation（論理式評価）

逆ポーランド記法（RPN）で表された論理式を `true` / `false` に評価する。

0/1 をスタックに積み、演算子が来たら必要な値を取り出して計算し、結果を積み直す。二項演算では先に取り出した値が右辺になる。

| 記号 | 意味 |
| --- | --- |
| ! | 否定 NOT |
| & | 論理積 AND |
| \| | 論理和 OR |
| ^ | 排他的論理和 XOR |
| > | 含意（A が真なら B が真） |
| = | 同値（A と B の真理値が同じ） |

```bash
cargo test --locked instructions::evaluation::tests -- --nocapture
```

```rust
assert_eq!(eval_formula("10&"), false);
assert_eq!(eval_formula("10|"), true);
assert_eq!(eval_formula("10^"), true);
assert_eq!(eval_formula("10>"), false);
assert_eq!(eval_formula("01>"), true);
assert_eq!(eval_formula("11>"), true);
assert_eq!(eval_formula("10="), false);
assert_eq!(eval_formula("11="), true);
assert_eq!(eval_formula("1!"), false);
assert_eq!(eval_formula("1!!"), true);
assert_eq!(eval_formula("1011||="), true);
```

式の長さ L に対して時間 O(L)。

### ex04 — Truth table（真理値表）

変数の全組み合わせで式を評価し、真理値表を標準出力に表示する。

A〜Z の変数を抽出し、重複を除いてアルファベット順に並べる。ビットマスクで全代入を生成し、変数を0/1に置き換えて ex03 を呼び出す。

```bash
cargo test --locked instructions::truth_table::tests -- --nocapture
```

```rust
print_truth_table("AB&C|");
print_truth_table("AA&");
print_truth_table("BA>");
```

AB&C| の期待出力:

```text
| A | B | C | = |
|---|---|---|---|
| 0 | 0 | 0 | 0 |
| 0 | 0 | 1 | 1 |
| 0 | 1 | 0 | 0 |
| 0 | 1 | 1 | 1 |
| 1 | 0 | 0 | 0 |
| 1 | 0 | 1 | 1 |
| 1 | 1 | 0 | 1 |
| 1 | 1 | 1 | 1 |
```

AA& は A の1列と結果列、2行だけになる。BA> は A,B の順に列を並べ、結果は1,0,1,1。異なる変数が k 個なら 2^k 行。式の長さ L と出力処理を含めて O((L+k)2^k)。

### ex05 — Negation Normal Form（NNF：否定標準形）

論理式を、否定が変数の直後にだけ現れる形へ変換する。

RPN をノードの配列に解析し、二重否定や定数演算を簡約する。その後、タスクスタックで式をたどり、ド・モルガンの法則で否定を内側へ移動する。XOR・含意・同値は AND/OR/NOT に変換する。

```bash
cargo test --locked rewrite_rules::negation_normal_form::tests -- --nocapture
```

```rust
println!("{}", negation_normal_form("AB&!"));
println!("{}", negation_normal_form("AB|!"));
println!("{}", negation_normal_form("AB>"));
println!("{}", negation_normal_form("AB="));
println!("{}", negation_normal_form("AB^"));
println!("{}", negation_normal_form("AB|C&!"));
println!("{}", negation_normal_form("A!!"));
```

| 入力 | 有効な出力例 |
| --- | --- |
| `AB&!` | `A!B!\|` |
| `AB\|!` | `A!B!&` |
| `AB>` | `A!B\|` |
| `AB=` | `AB&A!B!&\|` |
| `AB^` | `AB\|A!B!\|&` |
| `AB\|C&!` | `A!B!&C!\|` |
| `A!!` | `A` |

A〜Z の変数を使った入力に対して、出力は変数と `!`・`&`・`|` だけになる。NNF の表し方は一意ではない。

### ex06 — Conjunctive Normal Form（CNF：連言標準形）

論理式を、OR で結んだ節を AND で結ぶ形式へ変換する。

ex05 で NNF にしてから OR の分配則を適用する。例えば `A OR (B AND C) = (A OR B) AND (A OR C)`。OR の分配時に恒真の節・重複リテラル・重複節を除き、RPN の出力では全ての AND を末尾にまとめる。

```bash
cargo test --locked rewrite_rules::conjunctive_normal_form::tests -- --nocapture
```

```rust
println!("{}", conjunctive_normal_form("ABCD&|&"));
println!("{}", conjunctive_normal_form("AB="));
println!("{}", conjunctive_normal_form("AB^"));
assert_eq!(conjunctive_normal_form("AA=A=A=A="), "A");
```

| 入力 | 有効な出力例 |
| --- | --- |
| `AB&!` | `A!B!\|` |
| `AB\|!` | `A!B!&` |
| `AB\|C&` | `AB\|C&` |
| `AB\|C\|D\|` | `ABCD\|\|\|` |
| `AB&C&D&` | `ABCD&&&` |
| `AB&!C!\|` | `A!B!C!\|\|` |
| `AB\|!C!&` | `A!B!C!&&` |
| `ABCD&\|&` | `ABC\|BD\|&&` |
| `AB>` | `A!B\|` |
| `AB=` | `A!B\|AB!\|&` |
| `AB^` | `AB\|A!B!\|&` |

CNF の表し方は一意ではない。分配によって出力の長さが指数的に増える場合がある。

### ex07 — SAT（充足可能性判定）

式を `true` にする変数の組み合わせが1つでも存在するか判定する。

異なる変数にビットを割り当て、全代入候補を列挙してスタックで評価する。真になる組み合わせが見つかった時点で `true` を返し、全て偽なら `false` を返す。

```bash
cargo test --locked rewrite_rules::sat::tests -- --nocapture
```

```rust
assert_eq!(sat("AB|"), true);
assert_eq!(sat("AB&"), true);
assert_eq!(sat("AA!&"), false);
assert_eq!(sat("AA^"), false);
assert_eq!(sat("AB^"), true);
assert_eq!(sat("A!"), true);
assert_eq!(sat("AB!&"), true);
assert_eq!(sat("A!A="), false);
```

異なる変数が k 個、式の長さが L なら最悪時間は O(L2^k)。

### ex08 — Powerset（冪集合）

入力集合の全ての部分集合を返す。入力の要素に重複がないことを前提とする。

空集合だけの結果から開始し、入力要素を1つずつ処理する。既存の各部分集合を複製して新しい要素を加え、結果に追加する。

```bash
cargo test --locked rewrite_rules::powerset::tests -- --nocapture
```

```rust
println!("{:?}", powerset(vec![]));
println!("{:?}", powerset(vec![1]));
println!("{:?}", powerset(vec![1, 2]));
println!("{:?}", powerset(vec![1, 2, 3]));
assert_eq!(powerset(vec![-1, 0, 2]).len(), 8);
```

```text
[[]]
[[], [1]]
[[], [1], [2], [1, 2]]
[[], [1], [2], [1, 2], [3], [1, 3], [2, 3], [1, 2, 3]]
```

n 要素の集合には 2^n 個の部分集合がある。返り値の `Vec<Vec<i32>>` に格納する整数は合計 n×2^(n−1) 個（n>0）で、出力を含むメモリ使用量は Θ(n2^n)。

### ex09 — Set evaluation（集合演算）

RPN の論理式を集合演算として評価する。`A` は入力の1番目、`B` は2番目の集合に対応する。

全入力集合の和集合 U を全体集合にする。スタックに集合を積み、各演算子について U の要素の所属を評価して結果を積み直す。

| 演算 | 集合としての意味 |
| --- | --- |
| ! | U に対する補集合 |
| & | 積集合 |
| \| | 和集合 |
| ^ | 対称差（どちらか一方に属する） |
| > | A の補集合と B の和集合 |
| = | A と B の両方に属する、または両方に属さない |

```bash
cargo test --locked rewrite_rules::set_evaluation::tests -- --nocapture
```

```rust
assert_eq!(eval_set("AB&", vec![vec![0, 1, 2], vec![0, 3, 4]]), vec![0]);
assert_eq!(eval_set("AB|", vec![vec![0, 1, 2], vec![3, 4, 5]]), vec![0, 1, 2, 3, 4, 5]);
assert_eq!(eval_set("A!", vec![vec![0, 1, 2]]), Vec::<i32>::new());

let sets = vec![vec![0, 1], vec![1, 2]];
assert_eq!(eval_set("AB&", sets.clone()), vec![1]);
assert_eq!(eval_set("AB|", sets.clone()), vec![0, 1, 2]);
assert_eq!(eval_set("AB^", sets.clone()), vec![0, 2]);
assert_eq!(eval_set("AB>", sets.clone()), vec![1, 2]);
assert_eq!(eval_set("AB=", sets.clone()), vec![1]);
assert_eq!(eval_set("A!B&", sets.clone()), vec![2]);
```

結果の要素の並び順は課題文では不問。

## Bonus（任意課題）

ex10・ex11 は `src/curve.rs` に実装している。

```bash
cargo test --locked curve::tests -- --nocapture
```

### ex10 — Curve（2次元座標の符号化）

2つの16ビット座標 (x,y) を [0,1) 内の一意な `f64` 値へ写像する。

Z-order（Morton code）を使う。x のビットを偶数位置、y のビットを奇数位置に交互に配置して32ビット整数 index を作り、2^32 で割る。全ての座標の組み合わせに異なる値が対応し、結果は `f64` で正確に表せる。

```bash
cargo test --locked curve::tests::first_four_points_follow_z_order -- --nocapture
cargo test --locked curve::tests::each_coordinate_bit_maps_to_its_own_index_bit -- --nocapture
```

```rust
let scale = 4294967296.0; // 2^32
assert_eq!(map(0, 0), 0.0);
assert_eq!(map(1, 0), 1.0 / scale);
assert_eq!(map(0, 1), 2.0 / scale);
assert_eq!(map(1, 1), 3.0 / scale);
assert_eq!(map(1, 2), 9.0 / scale);
assert_eq!(map(65535, 65535), 1.0 - 1.0 / scale);
```

### ex11 — Inverse function（逆変換）

ex10 で符号化した値を元の座標へ戻す。

値を2^32倍して index に戻し、偶数位置のビットを x、奇数位置のビットを y に取り出す。`reverse_map(map(x, y))` は元の座標になり、`map` の出力値に対する逆方向の往復でも元の値が得られる。

```bash
cargo test --locked curve::tests::preserves_both_round_trips_at_boundaries -- --nocapture
cargo test --locked curve::tests::first_four_points_follow_z_order -- --nocapture
cargo test --locked curve::tests::rejects_ -- --nocapture
```

```rust
let scale = 4294967296.0;
assert_eq!(reverse_map(0.0), (0, 0));
assert_eq!(reverse_map(1.0 / scale), (1, 0));
assert_eq!(reverse_map(2.0 / scale), (0, 1));
assert_eq!(reverse_map(3.0 / scale), (1, 1));
assert_eq!(reverse_map(9.0 / scale), (1, 2));
assert_eq!(reverse_map(1.0 - 1.0 / scale), (65535, 65535));

for (x, y) in [(0, 0), (1, 2), (0, 65535), (65535, 0), (65535, 65535)] {
    assert_eq!(reverse_map(map(x, y)), (x, y));
}
for index in [0u32, 1, 9, u32::MAX] {
    let n = f64::from(index) / scale;
    let (x, y) = reverse_map(n);
    assert_eq!(map(x, y), n);
}
```

入力範囲は `index / 2^32`（index = 0〜2^32−1）で表せる値。`1.0` や格子点の間の値を渡すと panic する。`rejects_` のテストは、この panic が発生することを確認する。
