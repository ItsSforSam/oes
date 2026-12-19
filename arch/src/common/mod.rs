//! Architecture independent variables
//!
// #![cfg_attr(not(doc), expect(unused_features))]
pub(crate) use crate::start_kernel;
use core::{fmt, marker::PhantomData};
#[doc(cfg(miri))]
#[cfg(any(miri, doc))]
pub mod miri;
pub mod rsdt;
#[cfg(feature = "uefi")]
pub mod uefi;
/// A completely opaque value
///
/// # Memory Layout
/// This type has the same in memory representation as inner type `T`, with the exception
/// that it *doesn't* allow for [niche](https://rust-lang.github.io/unsafe-code-guidelines/glossary.html#niche) optimizations.
/// See [`UnsafeCell`'s memory layout] for more details
///
///
///
///
/// Allows for "out-pointers"
///
/// [`UnsafeCell` memory layout]: core::cell::UnsafeCell#memory-layout
#[repr(transparent)]
pub struct Opaque<T> {
    value: core::cell::UnsafeCell<core::mem::MaybeUninit<T>>,
    /// We cannot have this type being moved around
    _pin: core::marker::PhantomData<(core::marker::PhantomPinned, T)>,
}
unsafe impl<T> bytemuck::Zeroable for Opaque<T> {
    #[inline]
    fn zeroed() -> Self {
        // We just call our particular function, even tho it's
        // functionally the same as the default implementation
        Opaque::zeroed()
    }
}
impl<T> Opaque<T> {
    pub const fn new(value: T) -> Self {
        Opaque {
            value: core::cell::UnsafeCell::new(core::mem::MaybeUninit::new(value)),
            _pin: core::marker::PhantomData,
        }
    }

    pub const fn unit() -> Self {
        Opaque {
            value: core::cell::UnsafeCell::new(core::mem::MaybeUninit::uninit()),
            _pin: core::marker::PhantomData,
        }
    }
    pub const fn zeroed() -> Self {
        Opaque {
            value: core::cell::UnsafeCell::new(core::mem::MaybeUninit::zeroed()),
            _pin: core::marker::PhantomData,
        }
    }
    /// Returns a pointer to the opaque data
    pub const fn get(&self) -> *mut T {
        self.value.get().cast()
    }
    /// Unwraps consuming the value into the internal value
    ///
    /// # Safety
    pub unsafe fn into_inner(self) -> T
    where
        T: Sized,
    {
        // SAFETY: caller guarantees that value is valid
        unsafe { self.value.into_inner().assume_init() }
    }
}
impl<T> From<T> for Opaque<T> {
    fn from(value: T) -> Self {
        Opaque::new(value)
    }
}
impl<T> Default for Opaque<T> {
    /// When this is constructed it is uninitialized
    fn default() -> Self {
        Opaque::unit()
    }
}
/// This is based on Bindgen's [`__IncompleteArrayField`] from bindgen
///
/// This allows a C compliant flexible array member,
///
/// [`__IncompleteArrayField`]:https://rust-lang.github.io/rust-bindgen/using-fam.html#__incompletearrayfield
#[repr(transparent)]
#[derive(Default)]
// mark as dead code as it's not really needed
// and slate for it's removal if it has no use
struct IncompleteArrayField<T> {
    inner: [T; 0],
    _marker: PhantomData<T>,
}
#[expect(dead_code)]
impl<T> IncompleteArrayField<T> {
    #[inline]
    pub const fn new() -> Self {
        IncompleteArrayField {
            inner: [],
            _marker: PhantomData,
        }
    }
    #[inline]
    pub fn as_ptr(&self) -> *const T {
        self as *const _ as *const T
    }
    #[inline]
    pub fn as_mut_ptr(&mut self) -> *mut T {
        self as *mut _ as *mut T
    }
    #[inline]
    pub unsafe fn as_slice(&self, len: usize) -> &[T] {
        unsafe { core::slice::from_raw_parts(self.as_ptr(), len) }
    }
    #[inline]
    pub unsafe fn as_mut_slice(&mut self, len: usize) -> &[T] {
        unsafe { core::slice::from_raw_parts_mut(self.as_mut_ptr(), len) }
    }
}

impl<T> fmt::Debug for IncompleteArrayField<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("IncompleteArrayField")
    }
}
#[derive(Debug, PartialEq)]
struct SizeTooSmall {
    max_size: usize,
    size_needed: usize,
}
impl core::error::Error for SizeTooSmall {}
impl core::fmt::Display for SizeTooSmall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Buffer size too small, {} > {}", self.size_needed, self.max_size)
    }
}

/// A String which can have a max size
///
/// Similar to a [`CStr`]
#[derive(bytemuck::Zeroable)]
#[repr(transparent)]
pub struct MaxLenStr<const MAX: usize>([u8; MAX]);

// impl<const MAX:usize> TryFrom<&core::ffi::CStr> for MaxLenStr<MAX>{
//     type Error=SizeTooSmall;

//     fn try_from(value: &core::ffi::CStr) -> Result<Self, Self::Error> {

//     }
// }
impl<const MAX: usize> From<[u8; MAX]> for MaxLenStr<MAX> {
    fn from(value: [u8; MAX]) -> Self {
        MaxLenStr(value)
    }
}
impl<const MAX: usize> AsRef<[u8]> for MaxLenStr<MAX> {
    fn as_ref(&self) -> &[u8] {
        &self.0
    }
}
