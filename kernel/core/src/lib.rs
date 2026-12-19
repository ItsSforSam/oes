#![feature(negative_impls)]
// #![feature(allocator_api)]
#![feature(never_type)]
#![feature(ptr_metadata)]
#![feature(deprecated_suggestion)]
#![feature(allocator_api)]
#![feature(c_variadic)]
#![no_std]

#[doc(inline)]
pub use oes_macros::*;

pub mod device;
pub mod error;
pub mod fs;
pub mod io;
pub mod marker;
pub mod panicking;
pub mod printk;
pub mod sync;
pub mod traits;
#[doc(inline)] // this is the preferred way if available
pub use oes_arch::common::Opaque;
// #[cfg(feature = "alloc")] // We use it regardless
extern crate alloc as liballoc;
#[cfg(feature = "alloc")]
pub mod alloc;
#[cfg(not(feature = "alloc"))]
mod alloc;
extern crate oes_sys as sys;
extern crate self as oes_kernel_core;
pub mod prelude {
    pub use crate::error::{Errno, ToErrno};
    pub use crate::traits::IntoUserSpace as _;
    pub use core::ffi::{
        CStr, //
        c_char,
        c_int,
        c_long,
        c_longlong,
        c_schar,
        c_short,
        c_uchar,
        c_uint,
        c_ulong,
        c_ulonglong,
        c_ushort,
        c_void,
    };
    #[cfg(feature = "alloc")]
    pub use liballoc::boxed::Box;
}

pub(crate) mod private {
    /// Internal Sealed crate
    pub trait Sealed {}
}
