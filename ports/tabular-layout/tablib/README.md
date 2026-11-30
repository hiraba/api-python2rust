# tablib-transpose

[English](#english) · [日本語](#日本語)

## English

Transpose rectangular datasets including header labels. The reference is `tablib.Dataset.transpose`. Accepts rectangular nonempty-width rows and optional unique string headers. An empty dataset yields null. With headers, the first original column supplies the new header values.

From the workspace root

```sh
cargo run --locked -p tablib-transpose
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"headers":["name","qty"],"rows":[["tea",3],["rice",2]]}' \
  http://127.0.0.1:8141/transpose
```

Example response

```json
{"headers":["name","tea","rice"],"rows":[["qty",3,2]]}
```

Use `BIND_ADDR` to set the listen address or call `tablib_transpose::transpose` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port tablib-transpose` to check this endpoint against Python.

[tablib 3.10.0](https://pypi.org/project/tablib/3.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

見出しを含む表データを転置。Python原版の `tablib.Dataset.transpose` に対応します。各行の列数が等しい1列以上の表と、任意の一意な文字列見出しを扱います。行がなければnullです。見出しがある場合は元の第1列から新しい見出しを作ります。

ワークスペースのルートで起動

```sh
cargo run --locked -p tablib-transpose
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"headers":["name","qty"],"rows":[["tea",3],["rice",2]]}' \
  http://127.0.0.1:8141/transpose
```

応答例

```json
{"headers":["name","tea","rice"],"rows":[["qty",3,2]]}
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `tablib_transpose::transpose` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port tablib-transpose` を付けると単体で検証できます。

[tablib 3.10.0](https://pypi.org/project/tablib/3.10.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
