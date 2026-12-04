@echo off
wasm-pack build --target web --release
del pkg\.gitignore
