# poetry-caret

[English](#english) · [日本語](#日本語)

## English

Test versions against Poetry caret requirements. The reference is `poetry.core.constraints.version.parse_constraint`. Accepts ^MAJOR, ^MAJOR.MINOR or ^MAJOR.MINOR.PATCH and one-to-three-component candidate versions of nonnegative u32 integers. Covers zero-major compatibility rules.

From the workspace root

```sh
cargo run --locked -p poetry-caret
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"requirement":"^0.2.3","version":"0.2.9"}' \
  http://127.0.0.1:8120/allows
```

Example response

```json
true
```

Use `BIND_ADDR` to set the listen address or call `poetry_caret::allows` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port poetry-caret` to check this endpoint against Python.

[poetry-core 2.5.0](https://pypi.org/project/poetry-core/2.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Poetryのキャレット制約への適合を判定。Python原版の `poetry.core.constraints.version.parse_constraint` に対応します。^MAJOR・^MAJOR.MINOR・^MAJOR.MINOR.PATCHと、1～3要素の候補版を指定します。各要素は非負のu32で、メジャー0の互換規則にも対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p poetry-caret
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"requirement":"^0.2.3","version":"0.2.9"}' \
  http://127.0.0.1:8120/allows
```

応答例

```json
true
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `poetry_caret::allows` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port poetry-caret` を付けると単体で検証できます。

[poetry-core 2.5.0](https://pypi.org/project/poetry-core/2.5.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
