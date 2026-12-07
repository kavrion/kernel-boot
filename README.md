# kernel-boot

Protocolo de arranque compartido entre el loader UEFI y el kernel. Define
`BootInfo` (magic, versión, mapa de memoria, framebuffer GOP, RSDP, initrd,
cmdline, runtime services) y su validación.

## Contenido

- `BootInfo`: handoff completo, `repr(C)`.
- `kernel_image: PhysRange`: rango de la imagen PE cargada (LoadedImage).
- `MemoryMap` / `MemoryRegion` / `MemoryKind`: mapa UEFI simplificado.
- `FramebufferInfo` / `PixelFormat`: framebuffer GOP.
- `PhysRange`, `ByteSlice`: rangos prestados por el loader.
- `BootError`: causas de rechazo.

## Reglas

- El kernel **nunca** confía en punteros del loader sin `validate()`.
- `BootInfo` es un contrato versionado (`BOOT_VERSION`); un cambio incompatible
  sube la versión.
- `no_std`, sin dependencias, `unsafe` solo en accesores de slices prestados.

## Estado

F0.2: contrato versionado (`BOOT_VERSION=2`). El productor de `BootInfo` es el
stub UEFI en `kernel/src/bin/uefi.rs`; entrega mapa de memoria, **framebuffer
GOP**, **RSDP** y **rango de imagen PE** (`LoadedImage`). Faltan initrd y el
event log TPM (F1/F5).

## Build

```bash
cargo test -p kernel-boot
```

## License

GPL-3.0-or-later. Copyright (C) 2026 xscriptor <x@xscriptor.com>. See `LICENSE`.

## Workspace

This repository is part of the Kavrion kernel workspace. Cross-repo crates use
sibling path dependencies (`../kernel-*`); check out the full workspace to build.
