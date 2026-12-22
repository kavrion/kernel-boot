# kernel-boot — documentación

`docs/` es el portal de navegación del contrato de arranque de Kavrion. El repo
define qué información pasa el loader UEFI al kernel, en qué formato y qué se
puede comprobar antes de tocar un puntero. No implementa el arranque ni habla
con firmware: solo describe tipos, rangos y validación pura.

La carpeta separa navegación (este índice), contrato (`contrato.md`), estado y
pendientes (`estado.md`), uso (`uso.md`), licencia (`licencia.md`) y las páginas
de detalle: `tecnica.md` (diseño y garantías) y `estructura.md` (árbol y
límites). El código está en `src/` y los
tests de host viven dentro de `src/info.rs`; no hay carpeta `tests/`.

## Cómo usar esta carpeta

| Necesitas | Empieza por | Después |
|---|---|---|
| Entender el handoff firmware-kernel | `contrato.md` | `tecnica.md` §1-§3 |
| Saber qué está implementado y qué falta | `estado.md` | `tecnica.md` §8 |
| Saber qué valida `validate()` y qué no | `tecnica.md` §4 | [`../src/info.rs`](../src/info.rs) |
| Cambiar `BootInfo` o un tipo asociado | `estructura.md` §"Dónde añadir código" | Productor y consumidores |
| Ver el flujo real de arranque | `tecnica.md` §5 | `kernel/src/bin/uefi.rs` |
| Saber qué falta o qué es deuda | `estado.md` | `tecnica.md` §8 |

Regla de lectura: el contrato es pequeño y estable. Si una duda es de un campo,
un offset o una comprobación, ve a `tecnica.md`; si es de organización o de
dónde añadir un parser, ve a `estructura.md`. `contrato.md` resume la frontera
pública y `estado.md` concentra el estado y los pendientes.

## Inventario de documentos

| Documento | Qué contiene | Cuándo usarlo | A quién sirve | Secciones clave |
|---|---|---|---|---|
| [`../README.md`](../README.md) | Índice del repositorio | Enlaces a las páginas de `docs/` | Primera lectura | Enlaces |
| [`contrato.md`](contrato.md) | Propósito, contenido del contrato, reglas y enlaces canónicos. | Para entender qué se pasa y qué garantiza el contrato. | Implementador, reviewer, integrador. | Propósito, Contenido, Reglas |
| [`estado.md`](estado.md) | Estado F0.2, productor actual y pendientes. | Para saber qué está implementado y qué falta. | Implementador y reviewer. | Estado, Productor actual, Roadmap |
| [`uso.md`](uso.md) | Build, tests y dependencia del workspace. | Para compilar y ejecutar la suite de host. | Implementador e integrador. | Build y tests, Verificación, Workspace |
| [`licencia.md`](licencia.md) | Licencia doble y referencias del repo. | Antes de redistribuir o citar el crate. | Integrador y release. | Licencia, Referencias |
| [`tecnica.md`](tecnica.md) | Campos de `BootInfo`, tipos auxiliares, validación, flujo de arranque, versionado y limitaciones. | Para entender una garantía o preparar un cambio de contrato. | Implementador y reviewer. | §3 Estructura, §4 Validación, §5 Flujo, §6 Versionado |
| [`estructura.md`](estructura.md) | Árbol del repo, responsabilidad de `lib.rs`/`info.rs`, mapa de módulos, dónde añadir código y tests. | Antes de crear un módulo o mover lógica de validación. | Implementador e integrador. | §2 Responsabilidad, §3 Mapa, §4 Dónde añadir, §5 Tests |

El repo no tiene `tests/`, `benches/`, `examples/` ni binarios. Toda la API
pública se reexporta desde [`../src/lib.rs`](../src/lib.rs); la implementación
está concentrada en [`../src/info.rs`](../src/info.rs).

## Mapa orientado a tareas

| Pregunta real | Documento y sección | Código | Test |
|---|---|---|---|
| ¿Qué campos forman el handoff completo? | `tecnica.md` §3 | [`../src/info.rs`](../src/info.rs) (`BootInfo`) | `validates_good_boot_info` |
| ¿Qué comprueba exactamente `validate()`? | `tecnica.md` §4 | [`../src/info.rs`](../src/info.rs) (`BootInfo::validate`) | `validates_good_boot_info`, `rejects_bad_magic` |
| ¿Cómo calculo la RAM usable? | `tecnica.md` §4 | [`../src/info.rs`](../src/info.rs) (`usable_ram`) | Sin test directo; cubierto por `range_math` y el consumidor |
| ¿Qué pasa si la versión no coincide? | `tecnica.md` §6 | [`../src/info.rs`](../src/info.rs) (`BOOT_VERSION`) | Sin test dedicado; devuelve `UnsupportedVersion` |
| ¿Dónde se rellena el bloque en el arranque real? | `tecnica.md` §5 | `kernel/src/bin/uefi.rs` | `boot-smoke.sh`, `matrix-smoke.sh` |
| ¿Por qué el framebuffer y el initrd son `Option`? | `tecnica.md` §5 | [`../src/info.rs`](../src/info.rs) | Tests de host del consumidor |
| ¿Qué formatos de píxel se declaran? | `tecnica.md` §3 | [`../src/info.rs`](../src/info.rs) (`PixelFormat`) | Sin test dedicado; el consumidor valida el dibujo |
| ¿Cuántas regiones de memoria puede entregar el loader? | `tecnica.md` §5 | `kernel/src/bin/uefi.rs` (`MAX_REGIONS = 256`) | `boot-smoke.sh` |
| ¿Qué hago si no hay cmdline o initrd? | `tecnica.md` §5 | [`../src/info.rs`](../src/info.rs), productor UEFI | Sin test dedicado para el caso ausente; el productor los deja opcionales |
| ¿Cómo añado un campo o un parser de dominio? | `estructura.md` §"Dónde añadir código" | `../src/info.rs` o `../src/<dominio>.rs` | `#[cfg(test)] mod tests` |
| ¿Qué `unsafe` existe y con qué contrato? | `tecnica.md` §2 y §4 | [`../src/info.rs`](../src/info.rs) (`ByteSlice`, `MemoryMap`, `usable_ram`) | `range_math` |
| ¿Dónde van los tests de contrato y los smokes? | `estructura.md` §"Dónde van los tests" | `../src/info.rs`; `kernel-tests` | `cargo test`, QEMU/OVMF |
| ¿Qué consumidores tiene este contrato? | `tecnica.md` §2 | [`../src/lib.rs`](../src/lib.rs), `kernel-core` | `cargo check` del workspace |

## Mapa de módulos y entry points

| Módulo | Archivo(s) | Responsabilidad | API pública | Tests |
|---|---|---|---|---|
| Raíz | [`../src/lib.rs`](../src/lib.rs) | Declara `info`, aplica `no_std` fuera de tests y reexporta el contrato. | `BOOT_MAGIC`, `BOOT_VERSION`, `BootInfo`, `BootError`, `PhysRange`, `MemoryMap`, `MemoryRegion`, `MemoryKind`, `FramebufferInfo`, `PixelFormat`, `ByteSlice` | 0 |
| `info` | [`../src/info.rs`](../src/info.rs) | Constantes, structs/enums `repr(C)`, rangos, mapa, framebuffer, bytes prestados, validación y RAM usable. | Todos los tipos anteriores; `BootInfo::{validate, usable_ram}`, `PhysRange::{new, end, contains}` | 3 |

No hay más entry points ni módulos internos. Si un parser nuevo crece, el
criterio está en `estructura.md` §"Un parser o descriptor nuevo".

## Superficie pública y contratos estables

`BootInfo` es `repr(C)` y se compone de:

```text
magic/version
memory_map: MemoryMap -> [MemoryRegion { start, len, kind }]
framebuffer: Option<FramebufferInfo>
rsdp: Option<u64>
kernel_image: Option<PhysRange>
initrd: Option<PhysRange>
cmdline: ByteSlice
efi_runtime: Option<PhysRange>
tpm_event_log: Option<PhysRange>
```

Contratos que un consumidor puede asumir:

- `BOOT_MAGIC` y `BOOT_VERSION` identifican el layout. Un cambio incompatible de
  tamaño, orden o semántica sube la versión y obliga a actualizar productor y
  consumidores en el mismo bloque.
- `validate()` comprueba magic, versión, mapa no vacío, puntero de cmdline
  cuando su longitud no es cero y, si `kernel_image` es `Some`, que `start` y
  `len` no sean cero. No dereferencia punteros ni valida la geometría del
  framebuffer, el RSDP, el initrd, los rangos de runtime/TPM ni solapamientos.
- `usable_ram()` es `unsafe` porque recorre el mapa prestado; suma solo regiones
  `Conventional` y solo debe llamarse después de `validate()` y con un mapa que
  siga vivo.
- `ByteSlice::as_slice`, `MemoryMap::as_slice` y `usable_ram` son las únicas
  fronteras `unsafe`. El resto de la API es Rust seguro.
- `PhysRange::end()` satura en vez de desbordar; `contains()` usa el intervalo
  semiabierto `[start, end)`. `cargo test` fija ese comportamiento.

Ejemplo de consumo seguro tras el handoff:

```rust
use kernel_boot::{BootError, BootInfo};

fn read_handoff(boot: &BootInfo) -> Result<u64, BootError> {
    boot.validate()?;
    // SAFETY: validate() comprobó el magic, la versión y el puntero del mapa;
    // el loader garantiza que el mapa sigue vivo durante el arranque.
    Ok(unsafe { boot.usable_ram() })
}
```

Este patrón es el que debe seguir cualquier consumidor: validar primero y no
interpretar los campos prestados antes de hacerlo.

## Tests y verificación

| Tipo | Qué cubre | Comando |
|---|---|---|
| Host (3) | `BootInfo` válido, magic inválido y aritmética de `PhysRange`. | `cargo test -p kernel-boot --offline` |
| Compilación bare-metal | Que el contrato compila sin `std` para el target del kernel. | `cargo check -p kernel-boot --target x86_64-unknown-none --offline` |
| Arranque real | Productor UEFI, `validate()` en `kernel_main`, mapa, framebuffer e initrd. | `./repos/kernel-tests/qemu/boot-smoke.sh esp` |
| Matriz | Arranque con TCG/KVM, virtio y ext4; el contrato debe seguir siendo válido. | `TIMEOUT=90 ./repos/kernel-tests/qemu/matrix-smoke.sh` |
| Framebuffer | Geometría y formato observables por píxeles. | `cargo xtask screenshot` |

Los smokes se ejecutan desde la raíz del workspace y necesitan la imagen
generada antes con `cargo xtask image`. Este repo no lanza QEMU por sí mismo.

No hay tests de contrato que comparen lo que ve el loader con lo que ve el
kernel, ni fuzzing de longitudes, punteros o versiones. Esa cobertura pertenece
a `kernel-tests` o a una infraestructura compartida futura.

## Límites, deuda y próximos pasos

- El productor UEFI rellena `cmdline` desde `LoadOptions` (UTF-16LE de UEFI o
  ASCII, máximo 512 bytes, copiado al heap antes de `ExitBootServices`);
  `efi_runtime`/`tpm_event_log` siguen en `None` y el consumidor no debe
  asumir que existen.
- El event log TPM sigue pendiente.
- `validate()` no comprueba geometría de framebuffer, RSDP, initrd, rangos de
  runtime/TPM ni solapamientos. El consumidor debe validar lo que use.
- No hay accesor seguro de `memory_map()` tras `validate()`; hoy se usa el
  accesor `unsafe` con el contrato documentado.
- Faltan tests de contrato QEMU/OVMF que comparen loader y kernel, fuzzing del
  bloque y tests de `size_of`/`offset_of` adicionales si el layout crece.
- El estado del workspace es F6 con red (TCP fiable, DHCP con renovación y
  rebinding, ICMP `SOCK_DGRAM`/`SOCK_RAW` y `ping_group_range`, netlink
  `ROUTE`), arranque de systemd 262 hasta Multi-User e instalación integrados.
  La identidad Kavrion, el arranque reducido a ~28 s y `xinstall` quedaron
  cerrados el 2026-12-17, con el flujo instalado confirmado en la ISO online
  final del 2026-12-20; la ISO live aún usa el kernel de compatibilidad Arch
  enmascarado con `quiet`, y ISO9660/SquashFS/loop para la live Kavrion son el
  siguiente hito. El contrato de arranque sigue en versión 2; cualquier campo
  nuevo debe coordinarse con el stub UEFI y con `kernel-core`.

## Documentos relacionados y reglas de dependencia

Dentro del workspace, por nombre:

- `kernel/README.md`: composición del arranque y uso real de `BootInfo`.
- `kernel-core/docs/README.md`: consumidor que reexporta varios tipos del
  contrato.
- `kernel-tests/qemu/README.md`: smokes de arranque, matriz y captura.
- [`docs/estado-y-roadmap.md`](../../../docs/estado-y-roadmap.md),
  [`docs/estructura.md`](../../../docs/estructura.md) y
  [`docs/build-y-pruebas.md`](../../../docs/build-y-pruebas.md): estado del
  workspace, organización y validación.
- [`kernel/docs/tecnica/01-arranque-y-abi.md`](../../kernel/docs/tecnica/01-arranque-y-abi.md)
  y [`kernel/docs/tecnica/08-proximos-pasos.md`](../../kernel/docs/tecnica/08-proximos-pasos.md):
  arranque real y cambios de fases posteriores que no deben alterar este
  contrato.

Reglas de dependencia:

```text
kernel-boot -> (nada)
kernel-core -> kernel-boot (reexporta tipos)
kernel (stub UEFI) -> kernel-boot (productor)
```

Este crate no depende de `kernel-abi`, de `kernel-core`, de `uefi` ni de
ningún crate externo. El productor vive fuera del repo y no se importa aquí:
solo se comparte el contrato.

## Cómo mantener este índice

1. Si añades o renombras un documento, actualiza el inventario y el mapa de
   tareas en el mismo cambio.
2. Si añades un campo, un enum o un parser, actualiza `tecnica.md` §3, la tabla
   de módulos y el test de layout correspondiente.
3. Si cambias `BOOT_VERSION`, actualiza productor, consumidores, este índice,
   `contrato.md`, `estado.md` y `tecnica.md` §6 en el mismo bloque.
4. Si cambia el estado de fases, actualiza `estado.md` y la sección de límites
   sin anunciar soporte que el productor todavía no entrega.
5. Verifica los enlaces relativos (`../src/...`, `../README.md`, `contrato.md`,
   `estado.md`, `uso.md`, `licencia.md`, `tecnica.md`, `estructura.md`). No uses
   rutas absolutas locales ni datos de entorno.
