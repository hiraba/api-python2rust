# parameterized-test-name

[English](#english) · [日本語](#日本語)

## English

Normalize parameterized test names. The reference is `parameterized.parameterized.to_safe_name`. Collapses runs of characters outside ASCII letters, digits and underscore to one underscore.

From the workspace root

```sh
cargo run --locked -p parameterized-test-name
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"size=3 / 日本語"}' \
  http://127.0.0.1:8302/test-name
```

Example response

```json
"size_3_"
```

Use `BIND_ADDR` to set the listen address or call `parameterized_test_name::test_name` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port parameterized-test-name` to check this endpoint against Python.

[parameterized 0.9.0](https://pypi.org/project/parameterized/0.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

テストケース名を整形。Python原版の `parameterized.parameterized.to_safe_name` に対応します。ASCII英数字とアンダースコア以外の連続部分を1個のアンダースコアに変換します。

ワークスペースのルートで起動

```sh
cargo run --locked -p parameterized-test-name
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":"size=3 / 日本語"}' \
  http://127.0.0.1:8302/test-name
```

応答例

```json
"size_3_"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `parameterized_test_name::test_name` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port parameterized-test-name` を付けると単体で検証できます。

[parameterized 0.9.0](https://pypi.org/project/parameterized/0.9.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
