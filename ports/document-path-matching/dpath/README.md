# dpath-search

[English](#english) · [日本語](#日本語)

## English

Find JSON values by a segment pattern. The reference is `dpath.search`. Matches exact object keys or * per segment. Returns path/value pairs sorted by path for object trees.

From the workspace root

```sh
cargo run --locked -p dpath-search
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"a":{"id":2},"b":{"id":4}},"pattern":"*/id"}' \
  http://127.0.0.1:8241/search
```

Example response

```json
[["a/id",2],["b/id",4]]
```

Use `BIND_ADDR` to set the listen address or call `dpath_search::search` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port dpath-search` to check this endpoint against Python.

[dpath 2.2.0](https://pypi.org/project/dpath/2.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

パスの区間パターンでJSON値を検索。Python原版の `dpath.search` に対応します。オブジェクトの各階層にキー名または*を指定し、パスと値の組をパス順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p dpath-search
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"document":{"a":{"id":2},"b":{"id":4}},"pattern":"*/id"}' \
  http://127.0.0.1:8241/search
```

応答例

```json
[["a/id",2],["b/id",4]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `dpath_search::search` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port dpath-search` を付けると単体で検証できます。

[dpath 2.2.0](https://pypi.org/project/dpath/2.2.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
