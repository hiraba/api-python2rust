# pystache-interpolate

[English](#english) · [日本語](#日本語)

## English

Render escaped and raw Mustache variables. The reference is `pystache.render`. Handles flat named string variables, triple braces and missing keys. Other tag types are rejected.

From the workspace root

```sh
cargo run --locked -p pystache-interpolate
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"Hello {{ name }} / {{{name}}}","values":{"name":"<Ada>"}}' \
  http://127.0.0.1:8265/interpolate
```

Example response

```json
"Hello &lt;Ada&gt; / <Ada>"
```

Use `BIND_ADDR` to set the listen address or call `pystache_interpolate::interpolate` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port pystache-interpolate` to check this endpoint against Python.

[pystache 0.6.8](https://pypi.org/project/pystache/0.6.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Mustacheのエスケープ付き・生の変数を展開。Python原版の `pystache.render` に対応します。文字列の変数、三重波括弧、欠けているキーに対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pystache-interpolate
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"template":"Hello {{ name }} / {{{name}}}","values":{"name":"<Ada>"}}' \
  http://127.0.0.1:8265/interpolate
```

応答例

```json
"Hello &lt;Ada&gt; / <Ada>"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pystache_interpolate::interpolate` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port pystache-interpolate` を付けると単体で検証できます。

[pystache 0.6.8](https://pypi.org/project/pystache/0.6.8/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
