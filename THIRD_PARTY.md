# Third-party components

The repository's [license](LICENSE) covers original IVA View material. Third-party software and notices retain their own terms. The application license does not impose new restrictions on those components. This source tree does not include precompiled decoder binaries.

| Component | Where to check |
| --- | --- |
| Rust dependencies | [Cargo.lock](Cargo.lock) pins versions. Review each crate's manifest, license files, notices and any vendored source for the target platform. |
| HDF5 reader | [HDF5 terms](HDF5-LICENSE.txt), [mat73 dependencies](mat73/Cargo.toml) and the transitive HDF5 and zlib sources. |
| Windows decoders | [Attributions](native/windows/THIRD-PARTY.txt), [notices](native/windows/codec-notices), [source URLs and hashes](native/windows/codec-deps.ps1), [build commands](native/windows/build.cmd). |
| macOS system integration | The Swift launcher, Quick Look extensions and ImageIO adapter use system frameworks provided by the OS. |

## Documentation images

The [photo viewer screenshot](docs/images/photo.png) displays [Mountain lake in Alps.jpg](https://commons.wikimedia.org/wiki/File:Mountain_lake_in_Alps.jpg), credited to an unknown photographer and released under [CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/). The source photograph is separate from the IVA View interface.

## Distribution checklist

The Windows build collects decoder notices in `Codecs/Notices`. These include files extracted from downloaded archives. Keep them with the matching build. That directory alone is not a complete license inventory for a downloadable package.

For any binary distribution, include the applicable project terms, attribution notices, third-party license texts and source materials or offers required by the respective licenses. Check LGPL components including LibRaw, libheif, libde265, Cairo and GLib for the specific release, including replacement and relinking requirements. Review any applicable patent licensing separately.

To inspect Rust dependencies for a given target, use `cargo tree --workspace --locked --target x86_64-pc-windows-msvc` or `cargo metadata --locked --format-version 1 --filter-platform aarch64-apple-darwin`. Keep local metadata output private because it contains absolute paths.

For a first-pass review, run `python tools/license_inventory.py x86_64-pc-windows-msvc` or substitute `aarch64-apple-darwin`. The CSV in `target/` identifies candidate license files in Cargo packages, including build and test dependencies. Empty entries require upstream review. The report searches nested directories and lists paths relative to each crate. Review the font notices in `epaint_default_fonts` (including Hack, Ubuntu and emoji fonts), vendored native code, and components downloaded by the Windows build separately. A file name alone does not establish which terms apply to a binary.
