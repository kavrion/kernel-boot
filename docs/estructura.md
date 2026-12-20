# kernel-boot — estructura

## Árbol

```text
kernel-boot/
├── Cargo.toml            # crate no_std, sin dependencias
├── LICENSE
├── NOTICE
├── README.md             # índice del repo y enlaces a docs/
├── rust-toolchain.toml   # toolchain del workspace (1.100.0)
├── src/
│   ├── lib.rs            # módulos y reexports públicos
│   └── info.rs           # todo el contrato: BootInfo y tipos auxiliares
└── docs/
    ├── README.md         # índice y estado
    ├── contrato.md       # propósito, campos del handoff y reglas
    ├── estado.md         # estado, productor actual y pendientes
    ├── uso.md            # build, tests y dependencia del workspace
    ├── licencia.md       # licencia doble y referencias
    ├── tecnica.md        # diseño, validación y flujo
    └── estructura.md     # este documento
```

El repo no tiene `tests/`, `benches/` ni `examples/`. Los tests unitarios están
en `src/info.rs` dentro de `#[cfg(test)] mod tests`.

## Responsabilidad de cada archivo

| Archivo | Responsabilidad |
|---|---|
| `Cargo.toml` | Paquete `kernel-boot`, edición 2024, `rust-version = 1.100`; sin `[dependencies]` |
| `src/lib.rs` | Declara `mod info` y reexporta la API pública (`BOOT_MAGIC`, `BOOT_VERSION`, `BootInfo`, ...). No debe contener lógica |
| `src/info.rs` | Constantes, structs/enums `repr(C)`, `PhysRange`, `MemoryMap`, `ByteSlice`, `FramebufferInfo`, `PixelFormat`, `BootInfo`, `BootError`, `validate()` y `usable_ram()` |
| `rust-toolchain.toml` | Pin de toolchain compartido; no añade dependencias al crate |
| `README.md` | Índice del repositorio y enlaces a `docs/` |
| `docs/README.md` | Índice de documentación y estado |
| `docs/contrato.md` | Propósito, contenido del contrato y reglas del handoff |
| `docs/estado.md` | Estado F0.2, productor actual y pendientes |
| `docs/uso.md` | Build, tests de host y dependencia del workspace |
| `docs/licencia.md` | Licencia doble y referencias |
| `docs/tecnica.md` | Contrato, validación, flujo de arranque y limitaciones |
| `docs/estructura.md` | Este mapa: qué hay y dónde va cada cosa |

## Mapa de módulos

```text
kernel-boot
└── info
    ├── constantes (BOOT_MAGIC, BOOT_VERSION)
    ├── rangos (PhysRange)
    ├── memoria (MemoryKind, MemoryRegion, MemoryMap)
    ├── pantalla (FramebufferInfo, PixelFormat)
    ├── bytes prestados (ByteSlice)
    ├── contrato (BootInfo)
    └── errores (BootError)
```

Relaciones externas:

- **Productor**: `kernel/src/bin/uefi.rs` rellena `BootInfo` antes del handoff.
- **Consumidor**: `kernel-core` reexporta parte de los tipos; `kernel` valida el
  bloque al entrar.
- No hay dependencias de `kernel-core`, `kernel-abi` ni crates externos.

## Dónde añadir código nuevo

### Un campo nuevo en `BootInfo`

1. Añade el campo en `src/info.rs` con el tipo ABI adecuado.
2. Actualiza `validate()` solo si el campo tiene una comprobación estructural
   que se pueda hacer sin dereferenciar punteros.
3. Sube `BOOT_VERSION` si el cambio es incompatible (layout o semántica).
4. Actualiza el productor (`kernel/src/bin/uefi.rs`) y los reexports de
   `kernel-core`/`kernel` en el mismo cambio coordinado.
5. Añade tests de `size_of`/`offset_of` y un caso de validación.
6. Actualiza `docs/tecnica.md` y este árbol.

### Un parser o descriptor nuevo (initrd, cmdline, tabla de firmware)

- Crea `src/<dominio>.rs` (por ejemplo `src/initrd.rs` o `src/cmdline.rs`) con
  la estructura, el parser puro y sus errores.
- Declara `mod <dominio>;` y reexporta solo lo que sea API pública en `lib.rs`.
- Mantén el parser sin I/O, sin asignación si no es imprescindible y con límites
  de longitud; devuelve errores tipados.
- Añade tests de host en el mismo archivo (`#[cfg(test)] mod tests`) con casos
  válidos, truncados y longitudes malformadas.
- Si el dominio supera el límite blando de 600 líneas, pártelo en una carpeta
  con `mod.rs` y submódulos por responsabilidad (`parse.rs`, `types.rs`,
  `tests.rs`).

### Un helper de validación o aritmética de rangos

- Vive en `src/info.rs` si es parte del contrato; si crece, extrae
  `src/range.rs` o `src/validate.rs`.
- No introduzcas `unsafe` nuevo: los accesores existentes ya están marcados y
  documentados.

## Dónde van los tests

- **Unitarios**: junto al código, en `#[cfg(test)] mod tests` dentro de
  `src/info.rs` o del módulo nuevo.
- **Layout ABI**: en el módulo que define el struct, con `size_of`/`offset_of`.
- **Contrato y arranque**: en `kernel-tests` (fuera de este repo), con QEMU/OVMF.
- **Fuzzing**: en la infraestructura de tests del workspace cuando exista; no
  añadir una carpeta `tests/` local solo para eso.

## Qué no debe entrar

- Código UEFI, FFI, `uefi`, `bootloader` ni ningún crate externo.
- MMIO, mapeo de framebuffer, page tables, allocador o acceso a hardware.
- Lógica del loader (leer ficheros, abrir GOP, `ExitBootServices`): eso es del
  stub en `kernel/src/bin/uefi.rs`.
- Política del kernel, scheduler, drivers o consola.
- `unsafe` nuevo fuera de los accesores de slices prestados y `usable_ram`.
- `unwrap()`/`expect()`/`todo!()`/`unimplemented!()` en código no-test.
- Copias de estructuras UEFI completas: el contrato es el subconjunto necesario.

## Límites y convenciones

- Límite blando de 600 líneas y duro de 800; `info.rs` es el único archivo de
  código y debe seguir siendo legible.
- `#[repr(C)]` en structs ABI; enums con `repr(u32)` cuando forman parte del
  layout.
- Documentación en español; identificadores y comentarios técnicos en inglés.
- Cualquier cambio de layout se coordina con productor y consumidores antes de
  cerrar el bloque.
