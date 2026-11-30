# spacy-filter-spans

[English](#english) · [日本語](#日本語)

## English

Resolve overlapping token spans longest first. The reference is `spacy.util.filter_spans`. Zero-based, nonempty half-open token intervals. Longer spans win and equally long spans prefer the earlier start. The result is in document order.

From the workspace root

```sh
cargo run --locked -p spacy-filter-spans
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"spans":[[0,2],[1,4],[4,5],[0,1]]}' \
  http://127.0.0.1:8089/filter-spans
```

Example response

```json
[[0,1],[1,4],[4,5]]
```

Use `BIND_ADDR` to set the listen address or call `spacy_filter_spans::filter_spans` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port spacy-filter-spans` to check this endpoint against Python.

[spacy 3.8.18](https://pypi.org/project/spacy/3.8.18/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

重複するトークン範囲を長い順に整理。Python原版の `spacy.util.filter_spans` に対応します。0始まりの空でない半開区間を指定します。長い範囲を優先し、長さが同じなら開始位置の早い方を残し、文書順に返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p spacy-filter-spans
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"spans":[[0,2],[1,4],[4,5],[0,1]]}' \
  http://127.0.0.1:8089/filter-spans
```

応答例

```json
[[0,1],[1,4],[4,5]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `spacy_filter_spans::filter_spans` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port spacy-filter-spans` を付けると単体で検証できます。

[spacy 3.8.18](https://pypi.org/project/spacy/3.8.18/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
