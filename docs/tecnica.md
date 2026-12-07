# kernel-boot — documentación técnica

## 1. Propósito

Fijar el contrato entre el firmware/loader y el kernel: qué información se pasa,
en qué formato y cómo se valida. Es la primera frontera de confianza.

## 2. Capa y dependencias

- Capa: boot/firmware.
- Depende de: nada.
- Consumido por: `kernel-core` (reexporta los tipos), `kernel`.
- `no_std`; `unsafe` confinado a `ByteSlice::as_slice` y `MemoryMap::as_slice`.

## 3. Estructura

```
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

## 4. Invariantes

1. `magic == BOOT_MAGIC` y `version == BOOT_VERSION`.
2. `memory_map` no vacío y con puntero válido.
3. `cmdline.ptr` no nulo si `len > 0`.
4. Los rangos `PhysRange` no se solapan con el kernel ni con MMIO reservado.
5. `framebuffer` describe un rango mapeable y un `stride` coherente.

## 5. Flujo

1. UEFI loader abre GOP y obtiene el mapa de memoria.
2. Carga initrd y cmdline.
3. Rellena `BootInfo` en memoria que sobreviva a `ExitBootServices`.
4. Salta al entry point del kernel.
5. El kernel llama `validate()` antes de tocar cualquier puntero.

## 6. Testing

- Tests de host para validación, rangos y layout.
- En F0: QEMU/OVMF verifica que el loader y el kernel ven lo mismo.
- Fuzzing del `BootInfo` (longitudes, punteros nulos, versiones).

## 7. Próximos pasos

1. Loader UEFI: implementado como stub en `kernel/src/bin/uefi.rs`
   (`uefi = 0.42.0` vendorizado, feature `uefi`).
2. Añadir `BootInfo::memory_map()` seguro tras validación.
3. Añadir RSDP/ACPI y framebuffer al productor (F0.1).
4. Tests de contrato con QEMU/OVMF.
5. Documentar el formato de imagen y el layout del initrd.
