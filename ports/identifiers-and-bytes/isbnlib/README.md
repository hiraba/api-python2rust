# isbnlib-isbn13

[English](#english) · [日本語](#日本語)

## English

Convert ISBN-10 to ISBN-13. The reference is `isbnlib.to_isbn13`. Validates the ISBN-10 checksum, accepts hyphens and spaces, and returns an empty string for an invalid number.

From the workspace root

```sh
cargo run --locked -p isbnlib-isbn13
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"isbn":"0-306-40615-2"}' \
  http://127.0.0.1:8315/isbn13
```

Example response

```json
"9780306406157"
```

Use `BIND_ADDR` to set the listen address or call `isbnlib_isbn13::isbn13` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port isbnlib-isbn13` to check this endpoint against Python.

[isbnlib 3.10.14](https://pypi.org/project/isbnlib/3.10.14/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ISBN-10をISBN-13に変換。Python原版の `isbnlib.to_isbn13` に対応します。ハイフンと空白を除去して検査数字を確認し、不正な番号には空文字列を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p isbnlib-isbn13
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"isbn":"0-306-40615-2"}' \
  http://127.0.0.1:8315/isbn13
```

応答例

```json
"9780306406157"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `isbnlib_isbn13::isbn13` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port isbnlib-isbn13` を付けると単体で検証できます。

[isbnlib 3.10.14](https://pypi.org/project/isbnlib/3.10.14/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
