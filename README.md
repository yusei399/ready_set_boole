# Ready, Set, Boole!

42 のブール代数・集合論の課題（Subject v2.1）を Rust で実装するプロジェクト。

- Mandatory: ex00〜ex09
- Bonus: ex10〜ex11（別ブランチに実装済み。現在の main には未統合）

## 実行方法

```bash
git clone https://github.com/yusei399/ready_set_boole.git
cd ready_set_boole
cargo test --locked
cargo run --release --locked
```

既に clone 済みの場合は、リポジトリのルートで `git pull --ff-only` を実行してから確認する。

```bash
make test
make run
```

現在のプログラムはコマンドライン引数で入力を受け取る CLI ではない。`cargo run` は main.rs にある全サンプルを実行し、以下の個別コマンドは各課題のユニットテストを実行する。関数呼び出し例は Rust のコードなので、任意の値を試す場合は main.rs の中に追加して `cargo run` する。テストでは主に成否が表示される。

## Mandatory

### ex00 — Adder（加算）

**目的:** 加算演算子を使わずに2つの自然数を足す。

**処理:** XOR で繰り上がりなしの和を計算し、AND と左シフトで繰り上がりを計算する。繰り上がりが0になるまで繰り返す。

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

例: 3 (0011) と 1 (0001) → XOR は 0010、繰り上がりは 0010 → 次の XOR は 0000、繰り上がりは 0100 → 結果 4。ビット幅に対して時間 O(log n)、補助空間 O(1)。

### ex01 — Multiplier（乗算）

**目的:** 乗算演算子を使わずに2つの自然数を掛ける。

**処理:** 乗数の最下位ビットが1なら ex00 の adder で被乗数を加える。被乗数を左シフト、乗数を右シフトして繰り返す。2×3 = 2+4 = 6。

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

u32 固定長では外側のループと adder の反復はいずれも最大32回で、時間・補助空間は O(1)。任意のビット幅へ一般化する場合は別途評価が必要。

### ex02 — Gray code（グレイコード）

**目的:** 隣接する数の符号が必ず1ビットだけ変化する形式に変換する。

**処理:** `n ^ (n >> 1)`。元のビットと1ビット右にずらした値を XOR する。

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

**目的:** 逆ポーランド記法（RPN）で表された論理式を true / false に評価する。

**処理:** 0/1 をスタックに積む。演算子が来たら必要な値を取り出して計算し、結果を積み直す。二項演算では先に取り出した値が右辺。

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

**目的:** 変数の全組み合わせで式を評価し、真理値表を標準出力に表示する。

**処理:** A〜Z の変数を抽出し、重複を除いてソートする。ビットマスクで全代入を生成し、変数を0/1に置き換えて ex03 を呼び出す。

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

**目的:** 論理式の意味を変えずに、否定を変数の直後にだけ置く。

**処理:** RPN をノードの配列に解析し、明示的なタスクスタックで変換する。二重否定を除去し、ド・モルガンの法則で否定を内側へ移動する。XOR・含意・同値を AND/OR/NOT に変換する。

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

変数・!・&・| 以外を出力しない（課題の有効入力について）。同値な別の文字列も正解になる。

### ex06 — Conjunctive Normal Form（CNF：連言標準形）

**目的:** 論理式を「OR で結んだ節を AND で結ぶ」形式へ変換する。

**処理:** ex05 で NNF にしてから OR の分配則を適用する。例えば A OR (B AND C) = (A OR B) AND (A OR C)。OR 分配時に恒真の節・重複リテラル・重複節を除く。RPN の出力では全 AND を末尾へまとめる。

```bash
cargo test --locked rewrite_rules::conjunctive_normal_form::tests -- --nocapture
cargo test --locked repeated_equivalence_does_not_accumulate_redundant_clauses -- --nocapture
cargo test --locked all_small_formulas_match_independently_constructed_truth_masks -- --nocapture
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

一般の CNF の出力は指数的に増え得る。PR #3 は不要な展開を抑え、80,571通りの小さな論理式による回帰検証を追加している。

### ex07 — SAT（充足可能性判定）

**目的:** 式を true にする変数の組み合わせが1つでも存在するか判定する。

**処理:** 異なる変数にビットを割り当て、全代入候補を列挙してスタックで評価する。true が見つかったらすぐに終了し、全て false なら false。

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

異なる変数 k 個、式の長さ L なら最悪時間 O(L2^k)。SAT は「すべての代入で真」ではなく「少なくとも1つの代入で真」。

### ex08 — Powerset（冪集合）

**目的:** 入力集合のすべての部分集合を返す。

**処理:** 空集合だけの結果から開始し、入力要素を1つずつ処理する。既存の各部分集合を複製して新しい要素を加え、結果に追加する。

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

n 要素なら部分集合は2^n 個。課題の O(2^n) は部分集合の個数として説明できるが、明示的な配列に含まれる整数の総数は n×2^(n−1)（n>0）であり、厳密な出力空間は Θ(n2^n)。

### ex09 — Set evaluation（集合演算）

**目的:** RPN の論理式を集合の演算として評価し、結果の集合を返す。

**処理:** 全入力集合の和集合 U を全体集合にする。スタックに集合を積み、各演算子について U の要素の所属を評価して結果を積み直す。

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

**現在の main には ex10/ex11 が含まれていない。** 既存の [fix/subject-compliance-and-bonus](https://github.com/yusei399/ready_set_boole/tree/fix/subject-compliance-and-bonus)（f7d295b9）で実行する。必須課題の最新版とは別の履歴なので、古いブランチで main を置き換えない。

```bash
# main の作業ディレクトリを保護して別の場所で確認する
git fetch origin
git worktree add --detach ../ready_set_boole_bonus origin/fix/subject-compliance-and-bonus
cd ../ready_set_boole_bonus
cargo test --locked curve::tests -- --nocapture
cargo run --release --locked
```

### ex10 — Curve（2次元座標の符号化）

**目的:** 2つの16ビット座標 (x,y) を [0,1] 内の一意な f64 値へ写像する。

**処理:** Z-order（Morton code）を使う。x のビットを偶数位置、y のビットを奇数位置に交互に配置して32ビット整数 index を作る。index を 2^32 で割る。f64 で正確に表せる値を用いるため、異なる座標が同じ値に衝突しない。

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

**目的:** ex10 で符号化した値を元の座標へ戻す。

**処理:** 値を2^32倍して index に戻す。偶数位置のビットを x、奇数位置のビットを y に取り出す。両方向の合成が元の値になることを確認する。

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

この実装の像は [0,1) の離散値。1.0 や格子点の間の値は定義域外なので panic する。課題は ex10 の像に対する逆関数を要求している。should_panic のテストは panic が発生すると成功する。

## 提出前チェック

```bash
git status --short
git branch --show-current
git log -1 --oneline
cargo test --locked
cargo test --release --locked
cargo build --release --locked
cargo run --release --locked
```

- [ ] Mandatory の最新版を提出する。
- [ ] Bonus を評価対象にする場合は、提出する同一コミットに ex10/ex11 も統合する。
- [ ] 各関数の処理と許可演算、計算量を説明できる。
- [ ] 42 の提出用 Git リポジトリに必要なコードが入っている。

参考：Ready, Set, Boole! v2.1 本文 pp.10–37（Mandatory）、44–47（Bonus）、48（Submission and peer-evaluation）。
