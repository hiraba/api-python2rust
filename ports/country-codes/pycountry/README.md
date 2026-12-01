# pycountry-country-name

[English](#english) · [日本語](#日本語)

## English

Look up an ISO 3166 country name. The reference is `pycountry.countries.get`. Looks up English country names by alpha-2, alpha-3 or three-digit numeric code in the pinned reference database.

From the workspace root

```sh
cargo run --locked -p pycountry-country-name
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"code":"jpn"}' \
  http://127.0.0.1:8268/country-name
```

Example response

```json
"Japan"
```

Use `BIND_ADDR` to set the listen address or call `pycountry_country_name::country_name` from Rust. Run the [comparison suite](../../../README.md#expansion-library-comparisons) with `--port pycountry-country-name` to check this endpoint against Python.

[pycountry 26.2.16](https://pypi.org/project/pycountry/26.2.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ISO 3166コードから国名を取得。Python原版の `pycountry.countries.get` に対応します。固定版の国名データを使用し、英字2文字・3文字または数字3桁で英語名を検索します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pycountry-country-name
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"code":"jpn"}' \
  http://127.0.0.1:8268/country-name
```

応答例

```json
"Japan"
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pycountry_country_name::country_name` を直接呼び出せます。[比較テスト](../../../README.md#追加60ライブラリの比較テスト)に `--port pycountry-country-name` を付けると単体で検証できます。

[pycountry 26.2.16](https://pypi.org/project/pycountry/26.2.16/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
