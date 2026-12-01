# pathvalidate-clean-posix-name

[English](#english) · [日本語](#日本語)

## English

Sanitize Linux file names. The reference is `pathvalidate.sanitize_filename`. Removes slashes and NUL characters and limits the UTF-8 output to 255 bytes. Input must be a relative basename.

From the workspace root

```sh
cargo run --locked -p pathvalidate-clean-posix-name
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"notes/2026.txt"}' \
  http://127.0.0.1:8298/clean-posix-name
```

Example response

```json
"notes2026.txt"
```

Use `BIND_ADDR` to set the listen address or call `pathvalidate_clean_posix_name::clean_posix_name` from Rust. Run the [comparison suite](../../../README.md#standards-library-comparisons) with `--port pathvalidate-clean-posix-name` to check this endpoint against Python.

[pathvalidate 3.3.1](https://pypi.org/project/pathvalidate/3.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

Linux用のファイル名を整形。Python原版の `pathvalidate.sanitize_filename` に対応します。スラッシュとNULを取り除き、UTF-8で255バイト以内に収めます。相対名を扱います。

ワークスペースのルートで起動

```sh
cargo run --locked -p pathvalidate-clean-posix-name
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"name":"notes/2026.txt"}' \
  http://127.0.0.1:8298/clean-posix-name
```

応答例

```json
"notes2026.txt"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pathvalidate_clean_posix_name::clean_posix_name` を直接呼び出せます。[比較テスト](../../../README.md#標準形式・科学計算ライブラリの比較テスト)に `--port pathvalidate-clean-posix-name` を付けると単体で検証できます。

[pathvalidate 3.3.1](https://pypi.org/project/pathvalidate/3.3.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
