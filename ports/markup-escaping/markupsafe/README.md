# markupsafe-escape

[English](#english) · [日本語](#日本語)

## English

Escape HTML metacharacters in plain strings. `markupsafe.escape` is the Python reference. Accept plain Unicode strings. The returned JSON string encodes ampersands, angle brackets and both quote characters using MarkupSafe’s exact entities.

From the workspace root

```sh
cargo run --locked -p markupsafe-escape
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"<a title=\"A&B\">"}' \
  http://127.0.0.1:8032/escape
```

Example response

```json
"&lt;a title=&#34;A&amp;B&#34;&gt;"
```

Use `BIND_ADDR` to change the listener or call `markupsafe_escape::escape` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port markupsafe-escape`.

[MarkupSafe 3.0.4](https://pypi.org/project/MarkupSafe/3.0.4/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

文字列のHTML特殊文字をエスケープ。`markupsafe.escape` を移植しました。通常のUnicode文字列を入力します。アンパサンド、山括弧、2種類の引用符をMarkupSafeと同じ実体参照に変換した文字列を返します。

ワークスペースのルートから起動

```sh
cargo run --locked -p markupsafe-escape
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"<a title=\"A&B\">"}' \
  http://127.0.0.1:8032/escape
```

応答例

```json
"&lt;a title=&#34;A&amp;B&#34;&gt;"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `markupsafe_escape::escape` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port markupsafe-escape` で選択できます。

[MarkupSafe 3.0.4](https://pypi.org/project/MarkupSafe/3.0.4/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
