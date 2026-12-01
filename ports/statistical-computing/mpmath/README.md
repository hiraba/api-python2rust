# mpmath-fibonacci

[English](#english) · [日本語](#日本語)

## English

Return exact Fibonacci numbers. The reference is `mpmath.fib`. Supports nonnegative indices through 10,000 and returns decimal digits as a string.

From the workspace root

```sh
cargo run --locked -p mpmath-fibonacci
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"index":100}' \
  http://127.0.0.1:8334/fibonacci
```

Example response

```json
"354224848179261915075"
```

Use `BIND_ADDR` to set the listen address or call `mpmath_fibonacci::fibonacci` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port mpmath-fibonacci` to check this endpoint against Python.

[mpmath 1.4.1](https://pypi.org/project/mpmath/1.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

フィボナッチ数を正確に計算。Python原版の `mpmath.fib` に対応します。0〜10,000の添字を受け取り、整数精度を保つ10進文字列で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p mpmath-fibonacci
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"index":100}' \
  http://127.0.0.1:8334/fibonacci
```

応答例

```json
"354224848179261915075"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mpmath_fibonacci::fibonacci` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port mpmath-fibonacci` を付けると単体で検証できます。

[mpmath 1.4.1](https://pypi.org/project/mpmath/1.4.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
