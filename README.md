# kernel-boot

Protocolo de arranque compartido entre el loader UEFI y el kernel. Define
`BootInfo` (magic, versión, mapa de memoria, framebuffer GOP, RSDP, imagen del
kernel, initrd, cmdline, runtime services y event log TPM) y su validación.

Estado F0.2 con contrato versionado (`BOOT_VERSION = 2`); 3 tests de host.

| Documento | Contenido |
|---|---|
| [docs/contrato.md](docs/contrato.md) | Propósito, campos del handoff y reglas del contrato. |
| [docs/estado.md](docs/estado.md) | Estado F0.2, productor actual y pendientes. |
| [docs/uso.md](docs/uso.md) | Build, tests y dependencia del workspace. |
| [docs/licencia.md](docs/licencia.md) | Licencia doble y referencias. |
| [docs/tecnica.md](docs/tecnica.md) | Diseño, validación, flujo de arranque y versionado. |
| [docs/estructura.md](docs/estructura.md) | Árbol, responsabilidades y dónde añadir código. |

Índice completo: [docs/README.md](docs/README.md).

Licencia: GPL-3.0-or-later o comercial Kavrion - X - Xscriptor; ver [LICENSE](LICENSE), [LICENSE-GPL-3.0](LICENSE-GPL-3.0) y [COMMERCIAL.md](COMMERCIAL.md).
