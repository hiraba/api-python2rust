# pypng-gray-pixels

[English](#english) · [日本語](#日本語)

## English

Decode grayscale PNG scanlines. The reference is `png.Reader.read`. Reads 8-bit grayscale PNG images without alpha, returning one row of sample bytes per scanline. The output is capped at four million pixels.

From the workspace root

```sh
cargo run --locked -p pypng-gray-pixels
```

In another terminal

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,2,0,0,0,2,8,0,0,0,0,87,221,82,248,0,0,0,14,73,68,65,84,120,156,99,96,112,96,104,248,15,0,3,5,1,192,78,51,91,233,0,0,0,0,73,69,78,68,174,66,96,130]}' \
  http://127.0.0.1:8374/gray-pixels
```

Example response

```json
[[0,64],[128,255]]
```

Use `BIND_ADDR` to set the listen address or call `pypng_gray_pixels::gray_pixels` from Rust. Run the [comparison suite](../../../README.md#practical-library-comparisons) with `--port pypng-gray-pixels` to check this endpoint against Python.

[pypng 0.20220715.0](https://pypi.org/project/pypng/0.20220715.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)

## 日本語

グレースケールPNGを画素行に復号。Python原版の `png.Reader.read` に対応します。8ビット・アルファなしのグレーPNGを行単位で返します。出力は400万画素までです。

ワークスペースのルートで起動

```sh
cargo run --locked -p pypng-gray-pixels
```

別のターミナルから呼び出し

```sh
curl --fail -H 'Content-Type: application/json' \
  -d '{"data":[137,80,78,71,13,10,26,10,0,0,0,13,73,72,68,82,0,0,0,2,0,0,0,2,8,0,0,0,0,87,221,82,248,0,0,0,14,73,68,65,84,120,156,99,96,112,96,104,248,15,0,3,5,1,192,78,51,91,233,0,0,0,0,73,69,78,68,174,66,96,130]}' \
  http://127.0.0.1:8374/gray-pixels
```

応答例

```json
[[0,64],[128,255]]
```

待受アドレスは `BIND_ADDR` で設定できます。Rustでは `pypng_gray_pixels::gray_pixels` を直接呼び出せます。[比較テスト](../../../README.md#実務ライブラリの比較テスト)に `--port pypng-gray-pixels` を付けると単体で検証できます。

[pypng 0.20220715.0](https://pypi.org/project/pypng/0.20220715.0/) · [LICENSE](LICENSE) · [Rust](src/lib.rs)
