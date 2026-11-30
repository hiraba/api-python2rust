# mutagen-syncsafe

[English](#english) · [日本語](#日本語)

## English

Encode ID3 syncsafe size integers. The reference is `mutagen.id3.BitPaddedInt.to_str`. Encodes unsigned values in one to eight 7-bit bytes using either byte order. Values that do not fit the specified width are rejected.

From the workspace root

```sh
cargo run --locked -p mutagen-syncsafe
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":504,"width":4,"big_endian":true}' \
  http://127.0.0.1:8111/encode
```

Example response

```json
[0,0,3,120]
```

Use `BIND_ADDR` to set the listen address or call `mutagen_syncsafe::encode` from Rust. Run the [comparison suite](../../../README.md#applied-library-comparisons) with `--port mutagen-syncsafe` to check this endpoint against Python.

[mutagen 1.48.1](https://pypi.org/project/mutagen/1.48.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

ID3のサイズをシンクセーフ整数に符号化。Python原版の `mutagen.id3.BitPaddedInt.to_str` に対応します。符号なし整数を1～8個の7ビットバイトに格納します。両バイト順に対応し、指定幅に収まらない値はエラーになります。

ワークスペースのルートで起動

```sh
cargo run --locked -p mutagen-syncsafe
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"value":504,"width":4,"big_endian":true}' \
  http://127.0.0.1:8111/encode
```

応答例

```json
[0,0,3,120]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `mutagen_syncsafe::encode` を直接呼び出せます。[比較テスト](../../../README.md#応用ライブラリの比較テスト)に `--port mutagen-syncsafe` を付けると単体で検証できます。

[mutagen 1.48.1](https://pypi.org/project/mutagen/1.48.1/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
