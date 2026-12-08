# kernel-boot — documentación

## Propósito

Este repo define el contrato de handoff entre el loader UEFI y el kernel:
`BootInfo`, el mapa de memoria, el framebuffer GOP, el RSDP, la imagen del
kernel, el initrd, el cmdline y los rangos de runtime/TPM. No hace I/O ni
depende del firmware: solo tipos, validación y utilidades puras.

## Estado actual

Implementado y testeado en host (3 tests):

- `BootInfo` versionado (`BOOT_VERSION = 2`) y `BootInfo::validate()`;
- `PhysRange`, `MemoryRegion`, `MemoryMap`, `MemoryKind`;
- `FramebufferInfo`, `PixelFormat`, `ByteSlice`;
- `BootError` y `usable_ram()` (requiere validación previa).

El productor real es el stub UEFI, fuera de este repo. Ya rellena mapa de
memoria, framebuffer, RSDP, imagen PE e initrd; el cmdline sigue vacío y el
event log TPM no existe.

Es un contrato estable en lo básico, no una implementación completa de
arranque: no valida geometría de framebuffer, solapamientos, RSDP ni initrd, y
no tiene tests de contrato QEMU/OVMF.

## Documentos

| Documento | Contenido |
|---|---|
| [`../README.md`](../README.md) | propósito, estado, build y reglas |
| [`tecnica.md`](tecnica.md) | diseño, campos, validación, versionado y limitaciones |
| [`estructura.md`](estructura.md) | árbol, responsabilidades, dónde añadir código y límites |

## Por dónde empezar

1. Lee `../README.md` para el propósito y las reglas.
2. Lee `tecnica.md` §3 y §4 para el layout y lo que `validate()` realmente
   comprueba.
3. Antes de tocar el contrato, lee `estructura.md` §"Dónde añadir código" y
   coordina el cambio con el productor en `kernel/src/bin/uefi.rs`.
4. Para una primera contribución segura, añade un test de host o mejora la
   documentación de un campo; no cambies `BOOT_VERSION` sin cambiar productor y
   consumidores.

## Build y tests

Desde la raíz del workspace:

```bash
cargo test -p kernel-boot
cargo check -p kernel-boot
```

No hay carpeta `tests/` en este repo; los tests unitarios viven junto al código
y los e2e de arranque en `kernel-tests`.

## Límites

- Sin dependencias ni crates externos.
- Sin UEFI, MMIO, allocación ni acceso a hardware.
- `unsafe` solo en los accesores de slices prestados y en `usable_ram`.
- El loader y el kernel son consumidores externos; este repo no implementa el
  arranque.
