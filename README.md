# SigmaOS-vfs

Virtual filesystem layer for SigmaOS.

- `MountTable` — mount/unmount with longest-prefix resolution
- `normalize` — canonical absolute path resolution (`.`/`..` collapse)
- `VfsError` — typed error surface for mount and path failures

## Usage

```rust
use sigmaos_vfs::MountTable;

let mut mt = MountTable::new();
mt.mount("/", "sigmafs", false)?;
mt.mount("/home", "ext4", true)?;
let (mount, rel) = mt.resolve("/home/user/file")?;
```

## Build & Test

```sh
cargo build
cargo test
cargo clippy
cargo fmt
```

## See Also

- [SigmaOS-memory-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-memory-manager) — physical frame allocator
- [SigmaOS-initramfs](https://github.com/AaryanSinghChauhan09/SigmaOS-initramfs) — initramfs image builder
