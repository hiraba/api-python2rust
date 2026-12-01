# whoosh-ngrams

[English](#english) · [日本語](#日本語)

## English

Tokenize search text into character n-grams. The reference is `whoosh.analysis.NgramTokenizer`. Returns indexing-mode tokens including spaces and punctuation. Supports lengths 1–32 and at most 8192 input characters.

From the workspace root

```sh
cargo run --locked -p whoosh-ngrams
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"日本語","min":1,"max":2}' \
  http://127.0.0.1:8157/ngrams
```

Example response

```json
["日","日本","本","本語","語"]
```

Use `BIND_ADDR` to set the listen address or call `whoosh_ngrams::ngrams` from Rust. Run the [comparison suite](../../../README.md#domain-library-comparisons) with `--port whoosh-ngrams` to check this endpoint against Python.

[Whoosh 2.7.4](https://pypi.org/project/Whoosh/2.7.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

検索用の文字n-gramを生成。Python原版の `whoosh.analysis.NgramTokenizer` に対応します。空白や記号を含む索引作成モードのトークンを返します。長さは1〜32、入力は8192文字までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p whoosh-ngrams
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"日本語","min":1,"max":2}' \
  http://127.0.0.1:8157/ngrams
```

応答例

```json
["日","日本","本","本語","語"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `whoosh_ngrams::ngrams` を直接呼び出せます。[比較テスト](../../../README.md#分野別ライブラリの比較テスト)に `--port whoosh-ngrams` を付けると単体で検証できます。

[Whoosh 2.7.4](https://pypi.org/project/Whoosh/2.7.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
