# SigmaOS-vfs

> Virtual filesystem layer — mount table, canonical path resolution, filesystem trait

SigmaOS's VFS abstraction: an in-memory mount table, canonical path
resolution (handling `.`, `..`, symlinks), and the `Filesystem` trait that
concrete drivers implement.

## Details

- **Kind:** library (`sigmaos_vfs`)
- **Language:** Rust
- **Maturity:** Implemented — compiles and passes AAA unit tests
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test --lib
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

Library crate — consumed by filesystem drivers and the kernel VFS layer.
Public surface: mount-table operations, `resolve()` canonicalization, and
the `Filesystem` trait.

## What's next

Concrete filesystem drivers (`sigmafs`, `tmpfs`) and syscall integration —
see `COMPONENT.toml`.

## Provides

`vfs`, `mount-table`, `path-resolution` (per `COMPONENT.toml`).

## See Also

- [SigmaOS-fs](https://github.com/AaryanSinghChauhan09/SigmaOS-fs)
- [SigmaOS-kernel](https://github.com/AaryanSinghChauhan09/SigmaOS-kernel)
