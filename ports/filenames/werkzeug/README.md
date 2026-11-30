# werkzeug-filename

[English](#english) · [日本語](#日本語)

## English

POSIX filename normalization. `werkzeug.utils.secure_filename` is the Python reference. Normalize a filename with the POSIX variant of Werkzeug’s ASCII rules on every OS. The result can be empty. This function transforms a string and performs no filesystem access.

From the workspace root

```sh
cargo run --locked -p werkzeug-filename
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"filename":"résumé final.pdf"}' \
  http://127.0.0.1:8026/secure-filename
```

Example response

```json
"resume_final.pdf"
```

Use `BIND_ADDR` to change the listener or call `werkzeug_filename::secure_filename` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port werkzeug-filename`.

[Werkzeug 3.1.9](https://pypi.org/project/Werkzeug/3.1.9/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

POSIX仕様のファイル名正規化。`werkzeug.utils.secure_filename` を移植しました。全OSでWerkzeugのPOSIX規則に合わせてファイル名をASCIIに正規化します。結果が空文字列になることがあります。処理対象は文字列です。

ワークスペースのルートから起動

```sh
cargo run --locked -p werkzeug-filename
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"filename":"résumé final.pdf"}' \
  http://127.0.0.1:8026/secure-filename
```

応答例

```json
"resume_final.pdf"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `werkzeug_filename::secure_filename` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port werkzeug-filename` で選択できます。

[Werkzeug 3.1.9](https://pypi.org/project/Werkzeug/3.1.9/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
