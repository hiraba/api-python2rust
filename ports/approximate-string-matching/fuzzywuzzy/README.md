# fuzzywuzzy-ratio

[English](#english) · [日本語](#日本語)

## English

Score fuzzy string similarity. The reference is `fuzzywuzzy.fuzz.ratio`. Uses the standard-library SequenceMatcher backend for up to 128 Unicode code points per input and returns an integer score from 0 to 100.

From the workspace root

```sh
cargo run --locked -p fuzzywuzzy-ratio
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"left":"python","right":"typhon"}' \
  http://127.0.0.1:8192/ratio
```

Example response

```json
67
```

Use `BIND_ADDR` to set the listen address or call `fuzzywuzzy_ratio::ratio` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port fuzzywuzzy-ratio` to check this endpoint against Python.

[fuzzywuzzy 0.18.0](https://pypi.org/project/fuzzywuzzy/0.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

文字列のあいまい一致スコアを計算。Python原版の `fuzzywuzzy.fuzz.ratio` に対応します。標準ライブラリのSequenceMatcherを使う原版に合わせ、各128文字までのUnicode文字列の一致度を0〜100で返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p fuzzywuzzy-ratio
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"left":"python","right":"typhon"}' \
  http://127.0.0.1:8192/ratio
```

応答例

```json
67
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `fuzzywuzzy_ratio::ratio` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port fuzzywuzzy-ratio` を付けると単体で検証できます。

[fuzzywuzzy 0.18.0](https://pypi.org/project/fuzzywuzzy/0.18.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
