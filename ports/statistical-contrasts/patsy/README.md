# patsy-treatment

[English](#english) · [日本語](#日本語)

## English

Build treatment contrast matrices. The reference is `patsy.contrasts.Treatment.code_without_intercept`. Uses ordered string levels and a zero-based reference index. Returns the integer design matrix and column suffixes for up to 512 levels.

From the workspace root

```sh
cargo run --locked -p patsy-treatment
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"levels":["red","green","blue"],"reference":1}' \
  http://127.0.0.1:8169/treatment
```

Example response

```json
[[[1,0],[0,0],[0,1]],["[T.red]","[T.blue]"]]
```

Use `BIND_ADDR` to set the listen address or call `patsy_treatment::treatment` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port patsy-treatment` to check this endpoint against Python.

[patsy 1.0.3](https://pypi.org/project/patsy/1.0.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

処置対比の行列を生成。Python原版の `patsy.contrasts.Treatment.code_without_intercept` に対応します。順序付きの水準名と0始まりの基準水準から、整数の計画行列と列名接尾辞を生成します。最大512水準です。

ワークスペースのルートで起動

```sh
cargo run --locked -p patsy-treatment
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"levels":["red","green","blue"],"reference":1}' \
  http://127.0.0.1:8169/treatment
```

応答例

```json
[[[1,0],[0,0],[0,1]],["[T.red]","[T.blue]"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `patsy_treatment::treatment` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port patsy-treatment` を付けると単体で検証できます。

[patsy 1.0.3](https://pypi.org/project/patsy/1.0.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
