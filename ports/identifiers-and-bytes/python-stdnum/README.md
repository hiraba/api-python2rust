# python-stdnum-luhn-digit

[English](#english) · [日本語](#日本語)

## English

Calculate a Luhn check digit. The reference is `stdnum.luhn.calc_check_digit`. Accepts decimal digits and preserves leading zeros.

From the workspace root

```sh
cargo run --locked -p python-stdnum-luhn-digit
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"digits":"7992739871"}' \
  http://127.0.0.1:8314/luhn-digit
```

Example response

```json
"3"
```

Use `BIND_ADDR` to set the listen address or call `python_stdnum_luhn_digit::luhn_digit` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port python-stdnum-luhn-digit` to check this endpoint against Python.

[python-stdnum 2.2](https://pypi.org/project/python-stdnum/2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Luhn検査数字を計算。Python原版の `stdnum.luhn.calc_check_digit` に対応します。先頭のゼロを保持した数字列から末尾に付ける検査数字を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p python-stdnum-luhn-digit
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"digits":"7992739871"}' \
  http://127.0.0.1:8314/luhn-digit
```

応答例

```json
"3"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `python_stdnum_luhn_digit::luhn_digit` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port python-stdnum-luhn-digit` を付けると単体で検証できます。

[python-stdnum 2.2](https://pypi.org/project/python-stdnum/2.2/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
