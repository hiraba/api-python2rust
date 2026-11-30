# glom-path

[English](#english) · [日本語](#日本語)

## English

Resolve explicit keys and array indices in JSON. The reference is `glom.glom with glom.Path`. Each path segment is a literal object key or a signed integer array index. Negative indices count backward. An empty path returns the input.

From the workspace root

```sh
cargo run --locked -p glom-path
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":{"a.b":[10,20]},"path":["a.b",-1]}' \
  http://127.0.0.1:8124/lookup
```

Example response

```json
20
```

Use `BIND_ADDR` to set the listen address or call `glom_path::lookup` from Rust. Run the [comparison suite](../../../README.md#interoperability-comparisons) with `--port glom-path` to check this endpoint against Python.

[glom 25.12.0](https://pypi.org/project/glom/25.12.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

明示したキーと添字でJSONをたどる。Python原版の `glom.glom with glom.Path` に対応します。各要素はそのままのオブジェクトキーか符号付き整数の配列添字です。負の添字は末尾を基準とし、空のパスは入力全体を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p glom-path
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":{"a.b":[10,20]},"path":["a.b",-1]}' \
  http://127.0.0.1:8124/lookup
```

応答例

```json
20
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `glom_path::lookup` を直接呼び出せます。[比較テスト](../../../README.md#相互運用ライブラリの比較テスト)に `--port glom-path` を付けると単体で検証できます。

[glom 25.12.0](https://pypi.org/project/glom/25.12.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
