# sphinx-path-filter

[English](#english) · [日本語](#日本語)

## English

Filter documentation paths by glob. The reference is `sphinx.util.matching.patfilter`. Supports literals, ?, *, and ** in POSIX paths without line terminators. A single star stays within a path segment.

From the workspace root

```sh
cargo run --locked -p sphinx-path-filter
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"paths":["docs/a.rst","docs/api/a.rst","docs/x.md"],"pattern":"docs/*.rst"}' \
  http://127.0.0.1:8107/filter-paths
```

Example response

```json
["docs/a.rst"]
```

Use `BIND_ADDR` to set the listen address or call `sphinx_path_filter::filter_paths` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port sphinx-path-filter` to check this endpoint against Python.

[Sphinx 9.1.1](https://pypi.org/project/Sphinx/9.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

globでドキュメントのパスを絞り込み。Python原版の `sphinx.util.matching.patfilter` に対応します。改行を含まないPOSIXパスを対象に、リテラル・?・*・**に対応します。単独の * はパス区切りを越えません。

ワークスペースのルートで起動

```sh
cargo run --locked -p sphinx-path-filter
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"paths":["docs/a.rst","docs/api/a.rst","docs/x.md"],"pattern":"docs/*.rst"}' \
  http://127.0.0.1:8107/filter-paths
```

応答例

```json
["docs/a.rst"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `sphinx_path_filter::filter_paths` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port sphinx-path-filter` を付けると単体で検証できます。

[Sphinx 9.1.1](https://pypi.org/project/Sphinx/9.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
