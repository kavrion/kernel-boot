# kernel-boot — documentación técnica

**Versión:** 0.2 · **Estado:** contrato F0.2 implementado y testeado en host

## 1. Propósito

Fijar el contrato entre el firmware/loader y el kernel: qué información se pasa,
en qué formato y cómo se valida. Es la primera frontera de confianza.

## 2. Capa y dependencias

- Capa: boot/firmware.
- Depende de: nada (ni `kernel-abi` ni crates externos).
- Consumido por: `kernel-core` (reexporta varios tipos), el stub UEFI
  (`kernel/src/bin/uefi.rs`) como productor y `kernel` en el arranque.
- `no_std`; el `unsafe` está confinado a `ByteSlice::as_slice`,
  `MemoryMap::as_slice` y `BootInfo::usable_ram`.

## 3. Estructura

```text
BootInfo
├── magic/version
├── memory_map: MemoryMap -> [MemoryRegion { start, len, kind }]
├── framebuffer: Option<FramebufferInfo>
├── rsdp: Option<u64>
├── kernel_image: Option<PhysRange>
├── initrd: Option<PhysRange>
├── cmdline: ByteSlice
├── efi_runtime: Option<PhysRange>
└── tpm_event_log: Option<PhysRange>
```

Tipos auxiliares:

| Tipo | Uso |
|---|---|
| `PhysRange` | rango físico `[start, start + len)` con `end()` y `contains()` |
| `MemoryKind` | subconjunto de tipos de memoria UEFI (`Conventional`, `LoaderData`, `Mmio`, `Reserved`, ...) |
| `MemoryMap` | puntero + longitud de un array de `MemoryRegion` prestado |
| `FramebufferInfo` | base, tamaño, ancho, alto, stride y formato de píxel GOP |
| `PixelFormat` | `Rgb`, `Bgr`, `BitMask`, `Unknown` (descriptor, no conversión) |
| `ByteSlice` | puntero + longitud de bytes prestados (cmdline) |
| `BootError` | `BadMagic`, `UnsupportedVersion`, `EmptyMemoryMap`, `NullPointer` |

## 4. Validación

`BootInfo::validate()` comprueba únicamente:

1. `magic == BOOT_MAGIC`;
2. `version == BOOT_VERSION`;
3. `memory_map.ptr` no nulo y `memory_map.len != 0`;
4. `cmdline.ptr` no nulo si `cmdline.len != 0`;
5. si `kernel_image` es `Some`, `start != 0` y `len != 0`.

No comprueba, y por tanto no debe asumirse:

- que `memory_map.ptr` apunte a memoria legible o que `len` sea correcto;
- geometría, `stride`, tamaño o formato del framebuffer;
- RSDP, initrd, `efi_runtime` ni `tpm_event_log`;
- solapamientos entre rangos o contra el kernel/MMIO;
- que `framebuffer.base` sea mapeable.

`usable_ram()` es `unsafe` porque recorre el mapa; solo debe llamarse después de
`validate()` y con un mapa válido.

## 5. Flujo de arranque

1. UEFI abre GOP y obtiene el mapa de memoria.
2. El stub lee el initrd (`EFI\BOOT\initramfs.cpio`) y la imagen cargada
   (`LoadedImage`), y localiza el RSDP en la config table.
3. Rellena `BootInfo` en memoria que sobreviva a `ExitBootServices`.
4. Salta al entry point del kernel.
5. El kernel llama `validate()` antes de tocar cualquier puntero.

Estado real del productor: el mapa se copia con un máximo de 256 regiones; el
framebuffer puede ser `None` si GOP no está disponible o es `BltOnly`; el initrd
puede ser `None` si no existe el fichero o falla la lectura. `cmdline` se
rellena desde `LoadOptions` (UTF-16LE o ASCII, máximo 512 bytes) y
`efi_runtime`/`tpm_event_log` no se rellenan todavía.

## 6. Versionado

`BOOT_MAGIC` y `BOOT_VERSION` identifican el contrato. Cualquier cambio de
layout o de semántica incompatible sube `BOOT_VERSION`, y el mismo cambio debe
actualizar:

- el productor (`kernel/src/bin/uefi.rs`);
- los reexports/consumidores de `kernel-core` y `kernel`;
- este documento y las pruebas de layout.

## 7. Testing

- Tests de host en `src/info.rs`: validación correcta, magic inválido y
  aritmética de `PhysRange` (3 tests).
- El smoke de arranque QEMU/OVMF vive en `kernel-tests`; no es un test de este
  crate.
- Pendiente: tests de contrato que comparen lo que ve el loader y lo que ve el
  kernel, fuzzing de longitudes/punteros/versiones y tests de `size_of`/
  `offset_of` adicionales si el layout crece.

## 8. Limitaciones y próximos pasos

1. Añadir el event log TPM (F1/F5).
2. Validar geometría del framebuffer y solapamientos de rangos.
3. Exponer `memory_map()` seguro tras `validate()`.
4. Documentar el formato del initrd y el layout de la imagen.
5. Añadir tests de contrato QEMU/OVMF y fuzzing del bloque.
