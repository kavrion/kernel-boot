//! kernel-boot: boot protocol shared by the UEFI loader and the kernel.
//!
//! The loader fills a [`BootInfo`]; the kernel validates it before using any
//! pointer. Nothing here performs I/O, so it is host-testable.
#![cfg_attr(not(test), no_std)]
#![deny(unsafe_op_in_unsafe_fn)]

mod info;

pub use info::{
    BOOT_MAGIC, BOOT_VERSION, BootError, BootInfo, ByteSlice, FramebufferInfo, MemoryKind,
    MemoryMap, MemoryRegion, PhysRange, PixelFormat,
};
