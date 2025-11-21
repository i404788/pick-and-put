# FLAGS=""
FLAGS="-C target-feature=+simd128"
RUSTFLAGS="$FLAGS" wasm-pack build --out-dir ../pick-and-put-app/src/pnp-lib --features wasm 
