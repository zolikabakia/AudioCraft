# The AppImage tools in this folder

`scripts/build-appimage.sh` makes the Linux AppImage with these two files, kept here so the
build needs no network. It checks them against `SHA256SUMS` before it uses them.

| File | From | SHA-256 |
|---|---|---|
| `appimagetool-x86_64.AppImage` | https://github.com/AppImage/appimagetool/releases (continuous build) | `e8c1169c4af66c3184d7ee110713d4be04befe671fa358e2c1591ee840553b03` |
| `runtime-x86_64` | https://github.com/AppImage/type2-runtime/releases (continuous build) | `617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46` |

Both were added on 2026-11-30, unchanged, from those release pages. The exact continuous build
was not written down when they were added; the hashes above are of the files as they are here.
To replace them, download the new files from the same pages, check them, and update
`SHA256SUMS` and this table together.

## Licences

`runtime-x86_64` becomes the start of every AudioCraft AppImage, so its parts ship with it. As the
runtime itself states, it is made of:

- the AppImage type-2 runtime: MIT licence (https://github.com/AppImage/type2-runtime/blob/main/LICENSE)
- libfuse: GNU LGPL 2.1 (https://github.com/libfuse/libfuse/blob/master/LGPL2.txt); its source is
  at https://github.com/libfuse/libfuse
- squashfuse: BSD-2-Clause (https://github.com/vasi/squashfuse/blob/master/LICENSE)
- zstd: BSD licence (https://github.com/facebook/zstd/blob/dev/LICENSE)
- zlib: zlib licence (https://zlib.net/zlib_license.html)
- musl libc: MIT licence (https://git.musl-libc.org/cgit/musl/tree/COPYRIGHT)

`appimagetool-x86_64.AppImage` (MIT licence, © Simon Peter and the AppImage contributors) only
builds the AppImage; it is not part of it. It carries the same runtime parts.

The AppImage holds a copy of this file as `usr/share/doc/audiocraft/APPIMAGE-RUNTIME.md`.
