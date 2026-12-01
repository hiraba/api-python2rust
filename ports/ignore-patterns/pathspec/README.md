# pathspec-ignore

[English](#english) · [日本語](#日本語)

## English

Match basename ignore rules against file paths. The reference is `pathspec.PathSpec.from_lines and match_file`. Supports ordered basename rules with literals, *, ?, leading negation and a trailing directory slash. Paths are relative POSIX file paths. The last matching rule wins.

From the workspace root

```sh
cargo run --locked -p pathspec-ignore
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"patterns":["*.log","!keep.log","build/"],"paths":["a/debug.log","keep.log","build/app","src/main.rs"]}' \
  http://127.0.0.1:8178/match-paths
```

Example response

```json
[true,false,true,false]
```

Use `BIND_ADDR` to set the listen address or call `pathspec_ignore::match_paths` from Rust. Run the [comparison suite](../../../README.md#specialist-library-comparisons) with `--port pathspec-ignore` to check this endpoint against Python.

[pathspec 1.1.1](https://pypi.org/project/pathspec/1.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ファイルパスをベース名の除外規則と照合。Python原版の `pathspec.PathSpec.from_lines and match_file` に対応します。リテラル・ワイルドカード・先頭の否定・末尾のディレクトリ記号を使うベース名規則に対応します。相対POSIXパスに対して最後に一致した規則を適用します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pathspec-ignore
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"patterns":["*.log","!keep.log","build/"],"paths":["a/debug.log","keep.log","build/app","src/main.rs"]}' \
  http://127.0.0.1:8178/match-paths
```

応答例

```json
[true,false,true,false]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pathspec_ignore::match_paths` を直接呼び出せます。[比較テスト](../../../README.md#用途別追加ライブラリの比較テスト)に `--port pathspec-ignore` を付けると単体で検証できます。

[pathspec 1.1.1](https://pypi.org/project/pathspec/1.1.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
