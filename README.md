# kernel-boot

Protocolo de arranque compartido entre el loader UEFI y el kernel. Define
`BootInfo` (magic, versión, mapa de memoria, framebuffer GOP, RSDP, imagen del
kernel, initrd, cmdline, runtime services y event log TPM) y su validación.

## Propósito

Fijar el contrato de handoff firmware/loader -> kernel: qué información se pasa,
en qué formato y qué se puede comprobar antes de tocar un puntero. Es la primera
frontera de confianza del arranque.

## Contenido

- `BootInfo`: handoff completo, `repr(C)`.
- `kernel_image: Option<PhysRange>`: rango de la imagen PE cargada
  (`LoadedImage`).
- `MemoryMap` / `MemoryRegion` / `MemoryKind`: mapa UEFI simplificado.
- `FramebufferInfo` / `PixelFormat`: framebuffer GOP.
- `PhysRange`, `ByteSlice`: rangos y bytes prestados por el loader.
- `BootError`: causas de rechazo de `validate()`.
- `BootInfo::validate()`: comprobación estructural del bloque.
- `BootInfo::usable_ram()`: suma de regiones `Conventional`; es `unsafe` y
  requiere `validate()` previo.

## Reglas

- El kernel **nunca** confía en punteros del loader sin `validate()`.
- `BootInfo` es un contrato versionado (`BOOT_VERSION`); un cambio incompatible
  sube la versión y obliga a actualizar productor y consumidores.
- `no_std`, sin dependencias. El `unsafe` está confinado a los accesores de
  slices prestados (`ByteSlice::as_slice`, `MemoryMap::as_slice`) y a
  `usable_ram`.
- `validate()` comprueba magic, versión, mapa no vacío, puntero de cmdline y
  rango de imagen. No valida geometría del framebuffer, RSDP, initrd, rangos de
  runtime/TPM ni solapamientos; eso queda para el consumidor o para una
  validación más estricta futura.

## Estado

F0.2 con contrato versionado (`BOOT_VERSION = 2`). Implementado en este repo:

- tipos y constantes del contrato;
- `validate()` con los errores `BadMagic`, `UnsupportedVersion`,
  `EmptyMemoryMap` y `NullPointer`;
- `PhysRange` con `end()` y `contains()`;
- `ByteSlice`/`MemoryMap` con accesores seguros solo bajo contrato `unsafe`;
- 3 tests de host (validación válida, magic inválido y aritmética de rangos).

El productor de `BootInfo` vive fuera de este repo, en el stub UEFI
(`kernel/src/bin/uefi.rs`). Hoy entrega mapa de memoria (hasta 256 regiones),
framebuffer GOP, RSDP, rango de imagen PE y el initrd leído de
`EFI\BOOT\initramfs.cpio` si existe. `cmdline` sigue vacío y
`efi_runtime`/`tpm_event_log` van a `None`.

Pendiente:

- cargar y validar cmdline;
- event log TPM (F1/F5);
- validación de geometría del framebuffer y de solapamientos;
- accesor seguro de `memory_map()` tras `validate()`;
- tests de contrato en QEMU/OVMF y fuzzing del bloque.

## Build y tests

Desde la raíz del workspace:

```bash
cargo test -p kernel-boot
cargo check -p kernel-boot
```

El repo no tiene workspace propio; el `Cargo.toml` de la raíz lo incluye como
miembro.

## Documentación

- [`docs/README.md`](docs/README.md): índice y estado.
- [`docs/tecnica.md`](docs/tecnica.md): diseño, validación y flujo de arranque.
- [`docs/estructura.md`](docs/estructura.md): árbol, responsabilidades y dónde
  añadir código.
## Licencia

Doble licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor. Copyright (C) 2026 Kavrion - X - Xscriptor <x@xscriptor.com>. Ver `LICENSE`, `LICENSE-GPL-3.0` y `COMMERCIAL.md`.

## Workspace

Este repositorio forma parte del workspace de kernel. Los crates cruzan a otros
repos con dependencias `path` hermanas (`../kernel-*`); para construir hay que
tener el workspace completo.
