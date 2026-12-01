# pip-index-locations

[English](#english) · [日本語](#日本語)

## English

Build pip project-index locations. The reference is `pip._internal.models.search_scope.SearchScope.get_index_urls_locations`. Canonicalizes ASCII distribution names and joins them to each supplied index base in order. Supply HTTP(S) index URLs without a query or fragment.

From the workspace root

```sh
cargo run --locked -p pip-index-locations
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"project":"Example_Pkg","indexes":["https://pypi.org/simple"]}' \
  http://127.0.0.1:8176/index-locations
```

Example response

```json
["https://pypi.org/simple/example-pkg/"]
```

Use `BIND_ADDR` to set the listen address or call `pip_index_locations::index_locations` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port pip-index-locations` to check this endpoint against Python.

[pip 26.3](https://pypi.org/project/pip/26.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

pipのプロジェクト別インデックスURLを生成。Python原版の `pip._internal.models.search_scope.SearchScope.get_index_urls_locations` に対応します。ASCIIの配布名を正規化し、指定順にインデックスのベースURLへ結合します。クエリ・フラグメントなしのHTTP(S)に対応します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pip-index-locations
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"project":"Example_Pkg","indexes":["https://pypi.org/simple"]}' \
  http://127.0.0.1:8176/index-locations
```

応答例

```json
["https://pypi.org/simple/example-pkg/"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pip_index_locations::index_locations` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port pip-index-locations` を付けると単体で検証できます。

[pip 26.3](https://pypi.org/project/pip/26.3/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
