# image-diff

Compute MSE and PSNR between two images from the command line.

## Usage

```
image-diff <IMAGE_A> <IMAGE_B> [--mse] [--psnr]
```

Both flags can be combined. At least one is required.

## Metrics

**MSE** — Mean Squared Error. Lower is better. Zero means identical.

**PSNR** — Peak Signal-to-Noise Ratio (dB). Higher is better. Infinite means identical.

**[Butteraugli](https://github.com/google/butteraugli)** -- measuring perceived differences between images

all operate on raw pixel bytes after decoding to RGBA8.  
The layout (grayscale / RGB / RGBA) does not need to match the source format.

## Build

```
cargo build --release
```

## Web UI

Open `index.html` in a browser after building the WASM bundle:

```
wasm-pack build --target web --out-dir pkg
```

Then serve the project root from any HTTP server (needed for WASM CORS):

```
python3 -m http.server 8080
```

Open http://localhost:8080 in your browser. Load two images of the same size and press Compute to see MSE and PSNR.

## Run tests

dataset : https://www2.eecs.berkeley.edu/Research/Projects/CS/vision/bsds/BSDS300-images.tgz


```
cargo insta test
```

## Phases

- [x] Phase 1 MSE, PSNR, CLI, unit/property/snapshot tests, test on real dataset (BSDS300), memory-mapped I/O (libc mmap)
- [x] Phase 2  test on real dataset (BSDS300), memory-mapped I/O (libc mmap)
- [x] Phase 3 SIMD (x86-64: SSE2, AVX2, AVX-512BW)
- [x] Phase 4 WASM bundle (wasm-bindgen, web UI)
