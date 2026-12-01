# publicsuffix2-suffix-match

[English](#english) · [日本語](#日本語)

## English

Match public suffix rules. The reference is `publicsuffix2.PublicSuffixList.get_tld`. Matches a supplied ASCII rule list with exact, wildcard and exception entries and the implicit star rule.

From the workspace root

```sh
cargo run --locked -p publicsuffix2-suffix-match
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rules":["com","co.uk","*.example","!city.example"],"domain":"shop.city.example"}' \
  http://127.0.0.1:8310/suffix-match
```

Example response

```json
"example"
```

Use `BIND_ADDR` to set the listen address or call `publicsuffix2_suffix_match::suffix_match` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port publicsuffix2-suffix-match` to check this endpoint against Python.

[publicsuffix2 2.20191221](https://pypi.org/project/publicsuffix2/2.20191221/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

公開サフィックス規則を照合。Python原版の `publicsuffix2.PublicSuffixList.get_tld` に対応します。与えられたASCII規則の完全一致・ワイルドカード・例外と暗黙の既定規則に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p publicsuffix2-suffix-match
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"rules":["com","co.uk","*.example","!city.example"],"domain":"shop.city.example"}' \
  http://127.0.0.1:8310/suffix-match
```

応答例

```json
"example"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `publicsuffix2_suffix_match::suffix_match` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port publicsuffix2-suffix-match` を付けると単体で検証できます。

[publicsuffix2 2.20191221](https://pypi.org/project/publicsuffix2/2.20191221/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
