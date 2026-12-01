# pronouncing-rhyme

[English](#english) · [日本語](#日本語)

## English

Extract a rhyme suffix and stress pattern. The reference is `pronouncing.rhyming_part and stresses`. Uses a single space-separated ARPAbet pronunciation with uppercase phones and optional stress digits 0–2. Returns the rhyme suffix and stress string.

From the workspace root

```sh
cargo run --locked -p pronouncing-rhyme
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"phones":"AH0 B AW1 T"}' \
  http://127.0.0.1:8220/rhyme
```

Example response

```json
["AW1 T","01"]
```

Use `BIND_ADDR` to set the listen address or call `pronouncing_rhyme::rhyme` from Rust. Run the [comparison suite](../../../README.md#computing-library-comparisons) with `--port pronouncing-rhyme` to check this endpoint against Python.

[pronouncing 0.3.0](https://pypi.org/project/pronouncing/0.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

発音記号列から韻と強勢パターンを取得。Python原版の `pronouncing.rhyming_part and stresses` に対応します。大文字のARPAbet音素と任意の強勢数字0〜2を空白で区切り、韻に使う末尾部分と強勢列を返します。

ワークスペースのルートで起動

```sh
cargo run --locked -p pronouncing-rhyme
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"phones":"AH0 B AW1 T"}' \
  http://127.0.0.1:8220/rhyme
```

応答例

```json
["AW1 T","01"]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pronouncing_rhyme::rhyme` を直接呼び出せます。[比較テスト](../../../README.md#計算・データ処理ライブラリの比較テスト)に `--port pronouncing-rhyme` を付けると単体で検証できます。

[pronouncing 0.3.0](https://pypi.org/project/pronouncing/0.3.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
