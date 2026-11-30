# petl-cut

[English](#english) · [日本語](#日本語)

## English

Project and reorder named table columns. The reference is `petl.cut`. Uses string headers and one or more named fields. Short rows supply JSON null for missing cells; repeated selections consume successive matching header positions. Output is limited to one million selected cells.

From the workspace root

```sh
cargo run --locked -p petl-cut
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":["name","qty"],"rows":[["tea",2],["rice"]],"fields":["qty","name"]}' \
  http://127.0.0.1:8093/cut
```

Example response

```json
[["qty","name"],[2,"tea"],[null,"rice"]]
```

Use `BIND_ADDR` to set the listen address or call `petl_cut::cut` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port petl-cut` to check this endpoint against Python.

[petl 1.8.0](https://pypi.org/project/petl/1.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

名前を指定して表の列を抽出・並べ替え。Python原版の `petl.cut` に対応します。文字列の見出しと1個以上の列名を指定します。短い行の欠損セルはnullとなり、同名の列を繰り返し選ぶと見出しの出現順に消費します。出力は100万セルまでです。

ワークスペースのルートで起動

```sh
cargo run --locked -p petl-cut
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"header":["name","qty"],"rows":[["tea",2],["rice"]],"fields":["qty","name"]}' \
  http://127.0.0.1:8093/cut
```

応答例

```json
[["qty","name"],[2,"tea"],[null,"rice"]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `petl_cut::cut` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port petl-cut` を付けると単体で検証できます。

[petl 1.8.0](https://pypi.org/project/petl/1.8.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
