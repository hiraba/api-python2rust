# emoji-english-name

[English](#english) · [日本語](#日本語)

## English

Look up an emoji's English shortcode. The reference is `emoji.demojize`. Looks up a single complete emoji sequence in the pinned English emoji database and returns null for other strings.

From the workspace root

```sh
cargo run --locked -p emoji-english-name
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"👩‍🚀"}' \
  http://127.0.0.1:8269/english-name
```

Example response

```json
":woman_astronaut:"
```

Use `BIND_ADDR` to set the listen address or call `emoji_english_name::english_name` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port emoji-english-name` to check this endpoint against Python.

[emoji 2.16.0](https://pypi.org/project/emoji/2.16.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

絵文字から英語ショートコードを取得。Python原版の `emoji.demojize` に対応します。固定版データを用いて絵文字1個分のUnicode列を検索し、見つからない場合はnullを返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p emoji-english-name
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"👩‍🚀"}' \
  http://127.0.0.1:8269/english-name
```

応答例

```json
":woman_astronaut:"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `emoji_english_name::english_name` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port emoji-english-name` を付けると単体で検証できます。

[emoji 2.16.0](https://pypi.org/project/emoji/2.16.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
