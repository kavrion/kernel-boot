# kernel-boot — contrato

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

## Referencias canónicas

- Estructura de `BootInfo`, validación y flujo de arranque: [`tecnica.md`](tecnica.md) §3-§5.
- Versionado: [`tecnica.md`](tecnica.md) §6.
- Archivos, módulos y límites: [`docs/README.md`](README.md) y [`estructura.md`](estructura.md).
- Estado y pendientes: [`estado.md`](estado.md).
