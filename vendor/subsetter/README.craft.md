# Local subsetter 0.2.6 copy

This is the crates.io subsetter 0.2.6 package (MIT OR Apache-2.0), packaged from upstream commit
`c3f23c67bc0190587f639bda84dc0005ca3f54d5` of https://github.com/typst/subsetter, with the patch
listed below. Krilla (`vendor/krilla`) is its one user here; the workspace patches `subsetter`
to this directory so that Krilla and subsetter read fonts with the same skrifa. Registry
bookkeeping files (`.cargo_vcs_info.json`, `.gitignore`, `.github/`), `Cargo.lock` and the
redundant original manifest are omitted. The upstream licence texts and `NOTICE` are retained.

## Patch ledger

| File | Patch | Touches |
|---|---|---|
| `patches/01-fontations-0.50.patch` | skrifa 0.50 and write-fonts 0.56 | `Cargo.toml` |

Each patch applies with `patch -p1` from this directory, in numeric order, to the pristine
crate. `SOURCE.json` records, for every retained file, the upstream hash (`upstream_sha256`)
and the hash after all patches (`sha256`), the files left out (`omitted_files`), and the hash of
the `.crate` download (`crate_sha256`).

Drop this copy, and the `subsetter` line of `[patch.crates-io]`, when a subsetter release on
skrifa 0.50 or later is out and Krilla's manifest names it.

## 01: skrifa 0.50 and write-fonts 0.56

The variable-fonts feature (instancing a variable font before it is subset) moves from skrifa
0.42 and write-fonts 0.48 (read-fonts 0.39) to skrifa 0.50 and write-fonts 0.56 (read-fonts
0.47). No source file changes: upstream's own move, typst/subsetter#47
(`e7db1a2de20f2b43213593be800bba39841c6002`), changes only the manifests on top of 0.2.6's
sources and three later fixes this copy does not take. The package's subset tests (the
`subsets` module of upstream's `tests/src`, which compares every glyph's outline and metrics in
the subset with the source font's through skrifa and ttf-parser; 141 tests) and its 12 library unit tests
pass on 0.2.6's sources with these versions.
