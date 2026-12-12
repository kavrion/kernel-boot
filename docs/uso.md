# kernel-boot — uso y verificación

## Build y tests

Desde la raíz del workspace:

```bash
cargo test -p kernel-boot
cargo check -p kernel-boot
```

El repo no tiene workspace propio; el `Cargo.toml` de la raíz lo incluye como
miembro.

## Verificación

La matriz completa de host, compilación bare-metal, arranque QEMU/OVMF, matriz y
framebuffer está en [`docs/README.md`](README.md) § Tests y verificación. Este repo no
lanza QEMU por sí mismo; los smokes se ejecutan desde la raíz del workspace y
necesitan la imagen generada antes con `cargo xtask image`.

## Workspace

Este repositorio forma parte del workspace de kernel. Los crates cruzan a otros
repos con dependencias `path` hermanas (`../kernel-*`); para construir hay que
tener el workspace completo.
