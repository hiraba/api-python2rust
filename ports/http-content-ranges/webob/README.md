# webob-content-range

[English](#english) · [日本語](#日本語)

## English

Resolve a single HTTP byte range. The reference is `webob.byterange.Range.content_range`. Supports closed, open-ended and positive suffix byte ranges with a positive resource length. An unsatisfiable range returns null.

From the workspace root

```sh
cargo run --locked -p webob-content-range
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"range":"bytes=3-8","length":6}' \
  http://127.0.0.1:8246/content-range
```

Example response

```json
"bytes 3-5/6"
```

Use `BIND_ADDR` to set the listen address or call `webob_content_range::content_range` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port webob-content-range` to check this endpoint against Python.

[WebOb 1.8.11](https://pypi.org/project/WebOb/1.8.11/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

HTTPの単一バイト範囲を解決。Python原版の `webob.byterange.Range.content_range` に対応します。閉区間・終端省略・末尾からの正の長さを扱い、範囲外ならnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p webob-content-range
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"range":"bytes=3-8","length":6}' \
  http://127.0.0.1:8246/content-range
```

応答例

```json
"bytes 3-5/6"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `webob_content_range::content_range` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port webob-content-range` を付けると単体で検証できます。

[WebOb 1.8.11](https://pypi.org/project/WebOb/1.8.11/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
