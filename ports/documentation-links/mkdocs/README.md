# mkdocs-relative-url

[English](#english) · [日本語](#日本語)

## English

Resolve links between documentation pages. The reference is `mkdocs.utils.get_relative_url`. Normalizes slash-separated site paths, treats a dotted source basename as a file and preserves destination directory slashes. Accepts at most one leading slash.

From the workspace root

```sh
cargo run --locked -p mkdocs-relative-url
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"guide/setup/","other":"api/index.html"}' \
  http://127.0.0.1:8148/relative-url
```

Example response

```json
"../guide/setup/"
```

Use `BIND_ADDR` to set the listen address or call `mkdocs_relative_url::relative_url` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port mkdocs-relative-url` to check this endpoint against Python.

[mkdocs 1.6.1](https://pypi.org/project/mkdocs/1.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文書ページ間の相対リンクを計算。Python原版の `mkdocs.utils.get_relative_url` に対応します。サイト内パスの親参照を正規化し、リンク先の末尾スラッシュを保持します。先頭スラッシュは1個まで指定できます。

ワークスペースのルートで起動

```sh
cargo run --locked -p mkdocs-relative-url
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"url":"guide/setup/","other":"api/index.html"}' \
  http://127.0.0.1:8148/relative-url
```

応答例

```json
"../guide/setup/"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mkdocs_relative_url::relative_url` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port mkdocs-relative-url` を付けると単体で検証できます。

[mkdocs 1.6.1](https://pypi.org/project/mkdocs/1.6.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
