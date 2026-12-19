use core::ffi::c_char;

#[repr(C, packed)]
#[derive(Debug, Clone)]
pub struct ACPISDTHeader {
    pub signature: [c_char; 4],
    pub len: u32,
    pub revision: u8,
    pub checksum: u8,
    pub oemid: [c_char; 6],
    pub oem_table_id: [c_char; 8],
    pub oem_revision: u32,
    pub creator_id: u32,
    pub creator_revision: u32,
}

impl ACPISDTHeader {}

#[repr(C)]
pub struct xsdt {
    header: ACPISDTHeader,
    pointer_to_other_sdt: crate::co::IncompleteArrayField<u64>,
}
impl xsdt {
    #[inline]
    #[expect(
        clippy::arithmetic_side_effects,
        reason = "we divide by a literal which doesn't cause this panic"
    )]
    fn pointer_array_size(&self) -> usize {
        ((self.header.len - (core::mem::size_of::<ACPISDTHeader>() as u32)) / 8) as usize
    }
}
