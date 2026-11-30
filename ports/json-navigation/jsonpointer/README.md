# jsonpointer-resolve

[English](#english) · [日本語](#日本語)

## English

Resolve escaped JSON Pointer paths through documents. `jsonpointer.resolve_pointer` is the Python reference. Use an empty pointer for the root, or slash-separated components with ~0 and ~1 escapes. Missing members return 422 unless a JSON default is provided. Array indices identify existing elements.

From the workspace root

```sh
cargo run --locked -p jsonpointer-resolve
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"a/b":[42]},"pointer":"/a~1b/0"}' \
  http://127.0.0.1:8036/resolve-pointer
```

Example response

```json
42
```

Use `BIND_ADDR` to change the listener or call `jsonpointer_resolve::resolve_pointer` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port jsonpointer-resolve`.

[jsonpointer 3.12](https://pypi.org/project/jsonpointer/3.12/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

エスケープを含むJSON Pointerで値を取得。`jsonpointer.resolve_pointer` を移植しました。空文字列はルート、各要素はスラッシュで区切り、~0・~1を使用できます。見つからないときは指定したdefaultを返し、省略時は422です。配列の添字は既存要素を指します。

ワークスペースのルートから起動

```sh
cargo run --locked -p jsonpointer-resolve
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"a/b":[42]},"pointer":"/a~1b/0"}' \
  http://127.0.0.1:8036/resolve-pointer
```

応答例

```json
42
```

待受先は `BIND_ADDR` で変更できます。Rustからは `jsonpointer_resolve::resolve_pointer` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port jsonpointer-resolve` で選択できます。

[jsonpointer 3.12](https://pypi.org/project/jsonpointer/3.12/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
