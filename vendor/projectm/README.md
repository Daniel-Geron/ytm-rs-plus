# projectM, for the MilkDrop visualizer

ytm-rs-plus builds [projectM](https://github.com/projectM-visualizer/projectm) into the Windows
app for its MilkDrop visualizer (`src/ui/milkdrop.rs`). `build.rs` compiles this folder with
the `cc` crate and MSVC, with no CMake, vcpkg or GLEW. Other systems build without it, and so
does a Windows build with `YTM_NO_PROJECTM=1` set; there MilkDrop isn't offered.

`VERSION` says which projectM this is: its `master` branch (4.2.0 in development), which
finds OpenGL's functions itself through glad, so it needs no GLEW.

## What's here

- `src/`: projectM's `src/libprojectM` (the library) and `src/api/include` (its C API), as
  they are upstream.
- `vendor/`: what projectM vendors itself and needs: glad (OpenGL loader), glm (math),
  hlslparser (turns presets' HLSL shaders into GLSL), projectm-eval (presets' expressions)
  and stb_image.
- `generated/`: what projectM's CMake would generate: `config.h`, `version.h`, the export
  headers (empty, for a static library), and the built-in shaders as C++ strings.
- `ytm-rs-shim.cpp`: not projectM's. The few calls that could throw a C++ exception, wrapped
  so that none reaches Rust.

## Updating

```
git clone --depth 1 https://github.com/projectM-visualizer/projectm.git pm
git -C pm submodule update --init --depth 1 vendor/projectm-eval
python vendor/projectm/update.py pm
```

`update.py` replaces `src/`, `vendor/` and `generated/`, copies projectM's license and writes
`VERSION`; this file, the shim and `update.py` stay. Bump `FLAGS` in `build.rs` if the
compiler flags change.

## Licenses

- projectM: GNU LGPL 2.1 (`LICENSE.txt`). The app is GPL 3, which the LGPL allows it to be
  combined with; this folder is projectM's source, as the LGPL asks.
- glad: its generated loader, `(WTFPL OR CC0-1.0) AND Apache-2.0`, as its files say.
- glm: MIT (the Happy Bunny License or MIT, at the user's choice). projectM's copy leaves out
  glm's own `copying.txt`.
- hlslparser: MIT (`vendor/hlslparser/LICENSE`).
- projectm-eval: MIT (`vendor/projectm-eval/LICENSE.md`).
- stb_image: public domain or MIT, at the user's choice, as the end of `stb_image.h` says.
