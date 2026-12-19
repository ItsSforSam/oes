use core::{marker::PhantomData, ptr::NonNull};

use crate::prelude::*;

#[repr(transparent)]
#[doc(alias = "mode_t")]
pub struct UMask(pub c_ushort);

bitflags::bitflags! {
    impl UMask:c_ushort{

    }

}
impl TryFrom<c_ushort> for UMask {
    /// Converts [`c_ushort`] into [`UMask`]
    ///
    /// This checks and any unknown bits returns [`Errno::Invalid`]
    #[inline]
    fn try_from(value: c_ushort) -> Result<Self, Errno> {
        UMask::from_bits(value).ok_or(Errno::Invalid)
    }

    type Error = Errno;
}
impl core::fmt::Debug for UMask {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_tuple("UMask").field(&self.0).finish()
    }
}

pub struct FileSystem {
    name: &'static str,
}

impl core::fmt::Debug for FileSystem {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.debug_struct("FileSystem").field("name", &self.name).finish()
    }
}

/// A INode object
///
///
/// # Lifetime
///
/// The `'fs` lifetime is so INode lives as long as the file system
#[derive(Debug)]
pub struct INode<'fs> {
    /// INode number
    ///
    /// There should be one per
    ino: u64,
    mode: UMask,
    _mark: PhantomData<&'fs ()>,
}
impl INode<'_> {
    pub fn inode_number(&self) -> u64 {
        self.ino
    }
}

pub trait FileOperations {
    #[inline]
    fn as_ref(&self) -> &Self
    where
        Self: Sized,
    {
        self
    }
}
