# nifly source and licenses

This helper builds the `include/`, `src/` and `external/` source directories from
[ousnius/nifly commit f445ebc2e6ace115bbc2de56c70c3562914c5c15](https://github.com/ousnius/nifly/tree/f445ebc2e6ace115bbc2de56c70c3562914c5c15).
The upstream `LICENSE` and `README.md`, including its credits, are retained in `vendor/nifly/`.
Upstream identifies its version as 1.0.0; the commit is the reproducibility pin.

Downloaded archive: `https://codeload.github.com/ousnius/nifly/tar.gz/f445ebc2e6ace115bbc2de56c70c3562914c5c15`

Archive SHA-256: `18c63431457e3793e0002bf0a8f7eecd7d77876507afb210ea0ffb3bdac8fff8`.

Local patch (2026-09-14): `include/NifUtil.hpp` uses `size_t` for the source and
destination cursors in `EraseVectorIndices`. Narrow removal indices must not
limit traversal of larger containers: 16-bit cursors wrapped at 65,536 elements,
causing an infinite loop or incorrect compaction. `tests/test_nif_util.cpp`
checks vectors and deques around that boundary; CTest applies a timeout.

Local patch (2026-12-21): `src/Objects.cpp` reads and writes the `NiSourceTexture`
pixel data ref for embedded textures in files newer than 10.0.1.3. nif.xml
(niftools/nifxml `292bb94`) stores that ref when `Use External` is 0 since
10.0.1.4, and `Use Internal` only up to 10.0.1.3. Upstream leaves `useInternal`
at its default `true` for newer files and skipped the 4-byte ref, so every later
field of the block was read 4 bytes early. With block sizes (20.2.0.5 and later)
the parsed length then differs from the stored one; Oblivion files have no block
sizes, so the blocks that follow are misread. `tests/test_preview.py` sums the
nif.xml block lengths of `ob-valid.nif` and `ob-embedded.nif` and checks the ref
bytes.

`VENDORED-SHA256SUMS` records the bundled files including these two patches. All
other vendored files remain unchanged from the pinned archive.

- nifly: GPL version 3; see the complete `vendor/nifly/LICENSE` and source headers.
- `external/half.hpp`: Christian Rau, MIT license retained in the header (actual bundled version 2.2.1).
- `external/Miniball.hpp`: Bernd Gaertner, GPL version 3 or later, complete notice retained in the header.
- Upstream credits ousnius, jonwd7, Caliente and NifTools contributors; retain its README credits when distributing source.

No Catch2 code, upstream test assets or game models are vendored. Eidos uses its own CMake target and Python acceptance test; there are no downloads during the build. Distributing the helper requires preserving these notices and providing its corresponding source under the applicable GPL terms. The release packager owns that packaging step.

The helper deliberately does not call `NifFile::Load`: that convenience method calls `PrepareData`, including triangle cleanup. It calls nifly's established `NiHeader` and block factory readers, then validates graph references and geometry before rendering output. Files from 20.2.0.5 on store block sizes: each supported block is read from its own bounded stream, and unsupported block bytes are skipped using the header's validated sizes. Oblivion files (20.0.0.4 and 20.0.0.5) have no block sizes, so every block is read in order from one stream by nifly's parser for its type, and a type without a parser fails the file. Every registered nifly parser can therefore receive untrusted bytes there; `README.md` describes the framing check and the process limits this relies on. Apart from the `NiSourceTexture` patch above, the vendored parser code is unchanged.
