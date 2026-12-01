# langcodes-standard-tag

[English](#english) · [日本語](#日本語)

## English

Standardize language, script and region tags. The reference is `langcodes.standardize_tag`. Accepts two-letter language tags with optional script and alpha or numeric region. Canonical forms use the pinned upstream aliases and suppress-script rules.

From the workspace root

```sh
cargo run --locked -p langcodes-standard-tag
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tag":"EN_latn_us"}' \
  http://127.0.0.1:8271/standard-tag
```

Example response

```json
"en-US"
```

Use `BIND_ADDR` to set the listen address or call `langcodes_standard_tag::standard_tag` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port langcodes-standard-tag` to check this endpoint against Python.

[langcodes 3.5.1](https://pypi.org/project/langcodes/3.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

言語・用字系・地域タグを正規化。Python原版の `langcodes.standardize_tag` に対応します。2文字の言語タグに任意の用字系と地域を指定できます。原版の別名と既定の用字系を使います。

ワークスペースのルートで起動

```sh
cargo run --locked -p langcodes-standard-tag
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"tag":"EN_latn_us"}' \
  http://127.0.0.1:8271/standard-tag
```

応答例

```json
"en-US"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `langcodes_standard_tag::standard_tag` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port langcodes-standard-tag` を付けると単体で検証できます。

[langcodes 3.5.1](https://pypi.org/project/langcodes/3.5.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
