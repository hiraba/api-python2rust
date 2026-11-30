# docutils-id

[English](#english) · [日本語](#日本語)

## English

Generate Docutils document identifiers. The reference is `docutils.nodes.make_id`. Accepts ASCII headings. Separators collapse to one hyphen and leading digits are removed.

The upstream nodes module is in the public domain. This Rust crate uses BSD-3-Clause. [Docutils copying terms](upstream-notices/COPYING.rst)

From the workspace root

```sh
cargo run --locked -p docutils-id
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"2.1  HTTP & JSON APIs"}' \
  http://127.0.0.1:8066/make-id
```

Example response

```json
"http-json-apis"
```

Use `BIND_ADDR` to set the listen address or call `docutils_id::make_id` from Rust. Run the [comparison suite](../../../README.md#toolkit-comparisons) with `--port docutils-id` to check this endpoint against Python.

[docutils 0.23](https://pypi.org/project/docutils/0.23/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Docutilsの文書内アンカー生成。Python原版の `docutils.nodes.make_id` に対応します。ASCII見出しを対象に区切り文字をハイフンにまとめ、先頭の数字を取り除きます。

原版のnodesモジュールはパブリックドメインです。このRustクレートはBSD-3-Clauseで配布します。[Docutilsの配布条件](upstream-notices/COPYING.rst)

ワークスペースのルートで起動

```sh
cargo run --locked -p docutils-id
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"2.1  HTTP & JSON APIs"}' \
  http://127.0.0.1:8066/make-id
```

応答例

```json
"http-json-apis"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `docutils_id::make_id` を直接呼び出せます。[比較テスト](../../../README.md#ツールキットの比較テスト)に `--port docutils-id` を付けると単体で検証できます。

[docutils 0.23](https://pypi.org/project/docutils/0.23/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
