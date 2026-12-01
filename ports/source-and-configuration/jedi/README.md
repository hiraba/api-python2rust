# jedi-module-names

[English](#english) · [日本語](#日本語)

## English

Locate top-level Python definitions. The reference is `jedi.Script.get_names`. Scans one-line pass-only functions and classes and integer assignments with ASCII identifiers. Returns name, kind, line and column.

From the workspace root

```sh
cargo run --locked -p jedi-module-names
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"x = 2\nclass Tea: pass\ndef brew(): pass"}' \
  http://127.0.0.1:8356/module-names
```

Example response

```json
[["x","statement",1,0],["Tea","class",2,6],["brew","function",3,4]]
```

Use `BIND_ADDR` to set the listen address or call `jedi_module_names::module_names` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port jedi-module-names` to check this endpoint against Python.

[jedi 0.20.1](https://pypi.org/project/jedi/0.20.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Pythonのトップレベル定義を抽出。Python原版の `jedi.Script.get_names` に対応します。ASCII識別子を使う整数代入、および本体がpassの1行関数・クラスを対象に、種類と位置を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p jedi-module-names
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"source":"x = 2\nclass Tea: pass\ndef brew(): pass"}' \
  http://127.0.0.1:8356/module-names
```

応答例

```json
[["x","statement",1,0],["Tea","class",2,6],["brew","function",3,4]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `jedi_module_names::module_names` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port jedi-module-names` を付けると単体で検証できます。

[jedi 0.20.1](https://pypi.org/project/jedi/0.20.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
