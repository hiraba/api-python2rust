# wcmatch-wildcard-select

[English](#english) · [日本語](#日本語)

## English

Select names using shell wildcards. The reference is `wcmatch.fnmatch.filter`. Matches case-sensitive ASCII names using literal characters, star and question mark. Leading dots can be matched.

From the workspace root

```sh
cargo run --locked -p wcmatch-wildcard-select
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["a.rs",".x.rs","x.ts"],"pattern":"*.rs"}' \
  http://127.0.0.1:8297/wildcard-select
```

Example response

```json
["a.rs",".x.rs"]
```

Use `BIND_ADDR` to set the listen address or call `wcmatch_wildcard_select::wildcard_select` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port wcmatch-wildcard-select` to check this endpoint against Python.

[wcmatch 12.0.4](https://pypi.org/project/wcmatch/12.0.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ワイルドカードで名前を選択。Python原版の `wcmatch.fnmatch.filter` に対応します。ASCIIの名前に対し、大文字小文字を区別して * と ? を照合します。先頭のドットも対象です。

ワークスペースのルートで起動

```sh
cargo run --locked -p wcmatch-wildcard-select
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"names":["a.rs",".x.rs","x.ts"],"pattern":"*.rs"}' \
  http://127.0.0.1:8297/wildcard-select
```

応答例

```json
["a.rs",".x.rs"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `wcmatch_wildcard_select::wildcard_select` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port wcmatch-wildcard-select` を付けると単体で検証できます。

[wcmatch 12.0.4](https://pypi.org/project/wcmatch/12.0.4/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
