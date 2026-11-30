# django-slug

[English](#english) · [日本語](#日本語)

## English

Unicode and ASCII URL slugs. `django.utils.text.slugify` is the Python reference. The default performs ASCII compatibility decomposition. Set `allow_unicode` for Unicode normalization; both modes lowercase the text and collapse spaces and hyphens.

From the workspace root

```sh
cargo run --locked -p django-slug
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Crème brûlée 東京","allow_unicode":true}' \
  http://127.0.0.1:8024/slugify
```

Example response

```json
"crème-brûlée-東京"
```

Use `BIND_ADDR` to change the listener or call `django_slug::slugify` directly in Rust. To run the upstream comparison, follow the shared setup and select `--port django-slug`.

[Django 6.1.3](https://pypi.org/project/Django/6.1.3/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [Test setup](../../../README.md#ecosystem-comparisons)

## 日本語

Unicode・ASCIIのURLスラッグ。`django.utils.text.slugify` を移植しました。既定はASCIIへの互換分解です。`allow_unicode` を指定するとUnicodeを保持します。両モードで小文字化し、空白とハイフンの連続をまとめます。

ワークスペースのルートから起動

```sh
cargo run --locked -p django-slug
```

別のターミナルから実行

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"text":"Crème brûlée 東京","allow_unicode":true}' \
  http://127.0.0.1:8024/slugify
```

応答例

```json
"crème-brûlée-東京"
```

待受先は `BIND_ADDR` で変更できます。Rustからは `django_slug::slugify` を直接呼び出せます。比較テストは共通手順で環境を用意し、`--port django-slug` で選択できます。

[Django 6.1.3](https://pypi.org/project/Django/6.1.3/) · [BSD-3-Clause](LICENSE) · [Rust](src/lib.rs) · [比較テストの手順](../../../README.md#追加30件の比較テスト)
