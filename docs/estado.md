# kernel-boot — estado y pendientes

## Estado

F0.2 con contrato versionado (`BOOT_VERSION = 2`). Implementado en este repo:

- tipos y constantes del contrato;
- `validate()` con los errores `BadMagic`, `UnsupportedVersion`,
  `EmptyMemoryMap` y `NullPointer`;
- `PhysRange` con `end()` y `contains()`;
- `ByteSlice`/`MemoryMap` con accesores seguros solo bajo contrato `unsafe`;
- 3 tests de host (validación válida, magic inválido y aritmética de rangos).

## Productor actual

El productor de `BootInfo` vive fuera de este repo, en el stub UEFI
(`kernel/src/bin/uefi.rs`). Hoy entrega mapa de memoria (hasta 256 regiones),
framebuffer GOP, RSDP, rango de imagen PE y el initrd leído de
`EFI\BOOT\initramfs.cpio` si existe. `cmdline` se rellena desde
`LoadOptions` (máximo 512 bytes); `efi_runtime`/`tpm_event_log` van a `None`.

## Roadmap y pendientes

Pendiente:

- event log TPM (F1/F5);
- validación de geometría del framebuffer y de solapamientos;
- accesor seguro de `memory_map()` tras `validate()`;
- tests de contrato en QEMU/OVMF y fuzzing del bloque.

La fuente canónica de limitaciones y próximos pasos es [`tecnica.md`](tecnica.md)
§8. El detalle de lo que `validate()` no comprueba está en [`tecnica.md`](tecnica.md)
§4 y en [`contrato.md`](contrato.md) § Reglas.
