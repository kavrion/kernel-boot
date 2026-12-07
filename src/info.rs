//! Boot information structures.

/// Magic identifying an kernel boot block ("KERNELBOOT" + version).
pub const BOOT_MAGIC: u64 = 0x584B_424F_4F54_0001;
/// Current boot protocol version.
pub const BOOT_VERSION: u32 = 2;

/// A physical range `[start, start + len)`.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhysRange {
    pub start: u64,
    pub len: u64,
}

impl PhysRange {
    pub const fn new(start: u64, len: u64) -> Self {
        Self { start, len }
    }

    pub const fn end(self) -> u64 {
        self.start.saturating_add(self.len)
    }

    pub const fn contains(self, addr: u64) -> bool {
        addr >= self.start && addr < self.end()
    }
}

/// UEFI memory region kinds relevant to the kernel.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemoryKind {
    Conventional = 0,
    LoaderData = 1,
    BootServicesData = 2,
    BootServicesCode = 3,
    RuntimeServicesData = 4,
    RuntimeServicesCode = 5,
    AcpiReclaim = 6,
    AcpiNvs = 7,
    Mmio = 8,
    MmioPortSpace = 9,
    Reserved = 10,
    Unusable = 11,
}

/// A physical memory region.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MemoryRegion {
    pub start: u64,
    pub len: u64,
    pub kind: MemoryKind,
}

/// A borrowed array of memory regions owned by the loader.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MemoryMap {
    pub ptr: *const MemoryRegion,
    pub len: usize,
}

impl MemoryMap {
    pub const fn empty() -> Self {
        Self {
            ptr: core::ptr::null(),
            len: 0,
        }
    }

    /// # Safety
    /// `ptr/len` must point to a valid array that outlives the boot info.
    pub unsafe fn as_slice<'a>(&self) -> &'a [MemoryRegion] {
        if self.ptr.is_null() || self.len == 0 {
            &[]
        } else {
            // SAFETY: the caller guarantees the region is valid.
            unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
        }
    }
}

/// Framebuffer left by the firmware (GOP).
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramebufferInfo {
    pub base: u64,
    pub size: u64,
    pub width: u32,
    pub height: u32,
    /// Bytes per scanline.
    pub stride: u32,
    pub format: PixelFormat,
}

/// Pixel layout of the framebuffer.
#[repr(u32)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PixelFormat {
    Rgb = 0,
    Bgr = 1,
    BitMask = 2,
    Unknown = 3,
}

/// A borrowed byte slice owned by the loader.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ByteSlice {
    pub ptr: *const u8,
    pub len: usize,
}

impl ByteSlice {
    pub const fn empty() -> Self {
        Self {
            ptr: core::ptr::null(),
            len: 0,
        }
    }

    /// # Safety
    /// `ptr/len` must point to a valid byte range that outlives the boot info.
    pub unsafe fn as_slice<'a>(&self) -> &'a [u8] {
        if self.ptr.is_null() || self.len == 0 {
            &[]
        } else {
            // SAFETY: the caller guarantees the region is valid.
            unsafe { core::slice::from_raw_parts(self.ptr, self.len) }
        }
    }
}

/// Complete handoff from the loader to the kernel.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct BootInfo {
    pub magic: u64,
    pub version: u32,
    pub memory_map: MemoryMap,
    pub framebuffer: Option<FramebufferInfo>,
    pub rsdp: Option<u64>,
    pub kernel_image: Option<PhysRange>,
    pub initrd: Option<PhysRange>,
    pub cmdline: ByteSlice,
    pub efi_runtime: Option<PhysRange>,
    pub tpm_event_log: Option<PhysRange>,
}

/// Why a [`BootInfo`] was rejected.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BootError {
    BadMagic,
    UnsupportedVersion,
    EmptyMemoryMap,
    NullPointer,
}

impl BootInfo {
    /// Validate the boot block before any pointer is dereferenced.
    pub fn validate(&self) -> Result<(), BootError> {
        if self.magic != BOOT_MAGIC {
            return Err(BootError::BadMagic);
        }
        if self.version != BOOT_VERSION {
            return Err(BootError::UnsupportedVersion);
        }
        if self.memory_map.ptr.is_null() || self.memory_map.len == 0 {
            return Err(BootError::EmptyMemoryMap);
        }
        if self.cmdline.len != 0 && self.cmdline.ptr.is_null() {
            return Err(BootError::NullPointer);
        }
        if let Some(image) = self.kernel_image
            && (image.start == 0 || image.len == 0)
        {
            return Err(BootError::NullPointer);
        }
        Ok(())
    }

    /// Total usable RAM according to the memory map.
    ///
    /// # Safety
    /// The memory map must be valid; call [`BootInfo::validate`] first.
    pub unsafe fn usable_ram(&self) -> u64 {
        // SAFETY: validated by the caller.
        let map = unsafe { self.memory_map.as_slice() };
        map.iter()
            .filter(|r| matches!(r.kind, MemoryKind::Conventional))
            .map(|r| r.len)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid() -> BootInfo {
        static REGIONS: [MemoryRegion; 1] = [MemoryRegion {
            start: 0x1000,
            len: 0x1000,
            kind: MemoryKind::Conventional,
        }];
        BootInfo {
            magic: BOOT_MAGIC,
            version: BOOT_VERSION,
            memory_map: MemoryMap {
                ptr: REGIONS.as_ptr(),
                len: REGIONS.len(),
            },
            framebuffer: None,
            rsdp: None,
            kernel_image: Some(PhysRange::new(0x1000, 0x1000)),
            initrd: None,
            cmdline: ByteSlice::empty(),
            efi_runtime: None,
            tpm_event_log: None,
        }
    }

    #[test]
    fn validates_good_boot_info() {
        assert_eq!(valid().validate(), Ok(()));
    }

    #[test]
    fn rejects_bad_magic() {
        let mut info = valid();
        info.magic = 0;
        assert_eq!(info.validate(), Err(BootError::BadMagic));
    }

    #[test]
    fn range_math() {
        let r = PhysRange::new(0x1000, 0x1000);
        assert_eq!(r.end(), 0x2000);
        assert!(r.contains(0x1fff));
        assert!(!r.contains(0x2000));
    }
}
