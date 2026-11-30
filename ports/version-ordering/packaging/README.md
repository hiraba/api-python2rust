# packaging-versions

[English](#english) · [日本語](#日本語)

## English

Normalize and sort PEP 440 versions. `packaging.version.Version` is the Python reference. Parse each PEP 440 version and return normalized strings sorted by precedence. Equal versions retain input order. Numeric components must fit the Rust parser’s u64 representation.

From the workspace root

```sh
cargo run --locked -p packaging-versions
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"versions":["2.0","1.0rc1","v1.0","1.0.post1"]}' \
  http://127.0.0.1:8039/sort-versions
```

Example response

```json
["1.0rc1","1.0","1.0.post1","2.0"]
```

Use `BIND_ADDR` to change the listener or call `packaging_versions::sort_versions` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port packaging-versions`.

[packaging 26.4](https://pypi.org/project/packaging/26.4/) · [Apache-2.0 OR BSD-2-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

PEP 440のバージョンを正規化して整列。`packaging.version.Version` を移植しました。PEP 440を解釈して正規化した文字列を優先順位順に返します。同順位は入力順です。各数値成分はRustパーサーのu64の範囲が対象です。

ワークスペースのルートから起動

```sh
cargo run --locked -p packaging-versions
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"versions":["2.0","1.0rc1","v1.0","1.0.post1"]}' \
  http://127.0.0.1:8039/sort-versions
```

応答例

```json
["1.0rc1","1.0","1.0.post1","2.0"]
```

待受先は `BIND_ADDR` で変更できます。Rustからは `packaging_versions::sort_versions` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port packaging-versions` で選択できます。

[packaging 26.4](https://pypi.org/project/packaging/26.4/) · [Apache-2.0 OR BSD-2-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
