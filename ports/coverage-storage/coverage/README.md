# coverage-line-bits

[English](#english) · [日本語](#日本語)

## English

Pack covered line numbers into a bitmap. The reference is `coverage.numbits.nums_to_numbits`. Accepts nonnegative line numbers, including repeats. Limits the resulting bitmap to 1 MiB.

From the workspace root

```sh
cargo run --locked -p coverage-line-bits
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lines":[1,3,8,11]}' \
  http://127.0.0.1:8106/pack
```

Example response

```json
[10,9]
```

Use `BIND_ADDR` to set the listen address or call `coverage_line_bits::pack` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port coverage-line-bits` to check this endpoint against Python.

[coverage 7.18.0](https://pypi.org/project/coverage/7.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

カバレッジの行番号をビットマップに格納。Python原版の `coverage.numbits.nums_to_numbits` に対応します。重複を含む非負の行番号を指定できます。出力ビットマップは最大1 MiBです。

ワークスペースのルートで起動

```sh
cargo run --locked -p coverage-line-bits
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"lines":[1,3,8,11]}' \
  http://127.0.0.1:8106/pack
```

応答例

```json
[10,9]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `coverage_line_bits::pack` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port coverage-line-bits` を付けると単体で検証できます。

[coverage 7.18.0](https://pypi.org/project/coverage/7.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
