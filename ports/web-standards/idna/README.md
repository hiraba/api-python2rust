# idna-ascii-domain

[English](#english) · [日本語](#日本語)

## English

Encode internationalized DNS names. The reference is `idna.encode`. Applies nontransitional UTS #46 processing with STD3 rules and DNS length limits.

From the workspace root

```sh
cargo run --locked -p idna-ascii-domain
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"domain":"例え.テスト"}' \
  http://127.0.0.1:8304/ascii-domain
```

Example response

```json
"xn--r8jz45g.xn--zckzah"
```

Use `BIND_ADDR` to set the listen address or call `idna_ascii_domain::ascii_domain` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port idna-ascii-domain` to check this endpoint against Python.

[idna 3.20](https://pypi.org/project/idna/3.20/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

国際化ドメイン名をASCIIに変換。Python原版の `idna.encode` に対応します。UTS #46の非移行処理、STD3規則、DNS長制限を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p idna-ascii-domain
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"domain":"例え.テスト"}' \
  http://127.0.0.1:8304/ascii-domain
```

応答例

```json
"xn--r8jz45g.xn--zckzah"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `idna_ascii_domain::ascii_domain` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port idna-ascii-domain` を付けると単体で検証できます。

[idna 3.20](https://pypi.org/project/idna/3.20/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
