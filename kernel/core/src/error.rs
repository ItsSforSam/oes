//! Defines the [`Errno`] enum.
//!
//! This is a more generic error type where having complex error types is
//! simply not needed.
//!
//! These are aligned with our `errno.h` file.
//!
// for some reason this allows the macro to work, why? :shrug:
use ::oes_sys::*;

macro_rules! define_err {
    (
        // () => {
        //     ::core::compile_error!("Errno cannot be empty");
        // };
        $(
            $(#[$attr:meta])*
            $name:ident => $posix_name:ident,  $gen_msg:literal;
        )*
    ) => {
        ::paste::paste!{
        #[derive(Debug,Clone,Copy)]
        #[non_exhaustive]
        #[cfg_attr(doc,repr(i16))] // the exact repr doesn't matter
    pub enum Errno {
        $(

                $(#[$attr])*
                #[doc(alias = "" $posix_name "" )]
                #[expect(unused_attributes)]
                $name = ::oes_sys::$posix_name as _,


        )*
    }
    }
    // Errno can never be zero
    const _:() = {
        $(::core::assert!(::oes_sys::$posix_name != 0, );)*
    };
    // Errno, if interpreted as signed, cannot be able to be interpreted as a
    // negative
    // As well as any user-api non-error cannot be within this range as well
    // this is just due that we pass -Errno into the result register
    // also to note, the guaranteed minimum size for Errno is  bits due
    // to there being  variants of Errno defined by POSIX currently
    // and there can be more added (as we don't define all of them, as kernel space
    // doesn't need all of them, currently)
    //
    // We do this compile time check, even tho it's most likely not ever going to be reached
    // but doing this check doesn't hurt anythings
    const _:() = {
        $(
            ::core::assert!(($posix_name as i16) > 0, ::core::stringify!(Errno::$name value breaks userland guarantees ));
        )*
    };
    impl ::core::fmt::Display for Errno{
        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
            match self{
                $(
                    Errno::$name => f.write_str(::core::concat!(stringify!($name),": ",$gen_msg)),
                )*
            }
        }
    }
    impl Errno{

    }
    impl ::core::error::Error for Errno{}
    // SAFETY: we have a const compile time check if any values
    // passed into the Errno enum
    unsafe impl ::bytemuck::ZeroableInOption for Errno{ }
    ///
    unsafe impl ::bytemuck::CheckedBitPattern for Errno {
        #[doc(hidden)] // the exact
        type Bits = i16;

        fn is_valid_bit_pattern(bits: &Self::Bits) -> bool {
            // To avoid duplicating code
            // but if it's faster we can just match again and inline
            Errno::try_from(*bits).is_ok()

    }
}


    def_from_into!(
        $(
            $name => $posix_name;
        )*
        @end_of_errno
        u8, u16, i16, u32, i32, u64, i64, usize, isize


    );
};
    (@doc t )=>{

    }
}
macro_rules! def_from_into {

    (
        $(
            $name:ident => $No:ident;
        )*
        @end_of_errno

    ) => {
        /* */
    };

    (
        $($name:ident => $No:ident;)*
        @end_of_errno
        $num:ty
    ) => {
        // So, below there are multiple
        // `$(const $No:$num = ::oes_sys::$No as $num;)*`
        // Which this is because Rust doesn't implicitly convert between
        // integer types, which is usually fine, but since we TryFrom for multiple
        // different int types (literally the point of this macro)
        // We have to create a const variable due to
        // `$No as $num` is seen as a expression which is disallowed in match
        // statement.
        // This is just an annoying thing and I apologize to anyone using
        // cargo-expand at all on this file, for having each of these functions
        // expand to double the size.


        impl ::core::convert::TryFrom<$num> for Errno {


                type Error = FromIntError;
                fn try_from(__value: $num) -> ::core::result::Result<Self,Self::Error>{
                    $(
                        const $No:$num = ::oes_sys::$No as $num;
                    )*
                    match __value{
                    $(
                        $No => ::core::result::Result::Ok(Errno::$name),
                    )*
                    _ => ::core::result::Result::Err(FromIntError(()))

            }
        }
    }
            impl ::core::convert::TryFrom<::core::num::NonZero<$num>> for Errno {
                type Error = FromIntError;

                fn try_from(__value: ::core::num::NonZero<$num>) -> ::core::result::Result<Self,Self::Error>{
                    $(
                        const $No:$num = ::oes_sys::$No as $num;

                    )*


                    match __value.get(){
                    $(
                        $No => Ok(Errno::$name),
                    )*
                    _ => Err(FromIntError(()))

            }
        }
        }
        // No need to

    };
    (
        $($name:ident => $No:ident;)*
        @end_of_errno
        $num:ty, $($other:tt)*


    ) => {


        impl ::core::convert::TryFrom<$num> for Errno {
                type Error = FromIntError;
                fn try_from(__value: $num) -> ::core::result::Result<Self,Self::Error>{
                    $(
                        const $No:$num = ::oes_sys::$No as $num;

                    )*



                    match __value{
                    $(
                        $No => ::core::result::Result::Ok(Errno::$name),
                    )*
                    _ => ::core::result::Result::Err(FromIntError(()))

                }
            }
        }
            impl ::core::convert::TryFrom<::core::num::NonZero<$num>> for Errno {
                type Error = FromIntError;
                fn try_from(__value: ::core::num::NonZero<$num>) -> ::core::result::Result<Self,Self::Error>{
                    $(
                        const $No:$num = ::oes_sys::$No as $num;

                    )*
                    match __value.get(){
                    $(
                        $No => ::core::result::Result::Ok(Errno::$name),
                    )*
                    _ => ::core::result::Result::Err(FromIntError(()))

            }
        }
        }
        // impl ::core::convert::From<Errno> for $num {

        //         fn from(__value: Errno) -> $num {
        //             __value as $num
        //         }

        //     }

        // };
        //     impl ::core::convert::From<Errno> for ::core::num::NonZero<$num> {

        //         fn from(__value: Errno) -> Self {
        //           core::num::NonZero::new_unchecked(__value as _ )
        //         }
        //     }

        def_from_into!{
            $(
                $name => $No;
            )*
            @end_of_errno
            $(
                $other
            )*

        }
    }
    } /* End of scope */

define_err! {
    NoSys => ENOSYS,             "Function/syscall not implemented";

Invalid => EINVAL,           "Invalid Argument";
#[doc(alias="ENOTSUP")]
NotSupported => EOPNOTSUPP,            "Operation not supported";

// => ENOTSUP    EOPNOTSUPP

NoMem => ENOMEM,               "Cannot Allocate Memory";
#[doc(alias = "ENOBUFS")]
TooSmall => EOVERFLOW,            "Buffer is too small for requested data";

Blocked => EAGAIN,               "Resource temporarily unavailable, try again";

// => EINTR                "Syscall was interupted, try again";

// => ERESTART   EINTR

BadExchange => EBADE,                "Invalid exchange";

TooBig => E2BIG,                "Argument list is too big";

// FD Errors

InvalidFD => EBADF,               "Bad File Descriptor";

BadFD => EBADFD,              "File Descriptor in bad state";

SaleFD => ESTALE,              "Stale file handle";

// IO/File System errors

IO => EIO,                 "Input/Output error";
PermissionDenied => EPERM,               "Permission denied";
FileExists=> EEXIST,              "File Exists";
MaxFD=> EMFILE,              "Reached max open files";
MaxFDSystems=> ENFILE,              "Reached max open files for system";
FileBusy=> ETXTBSY,             "Text file busy (depends on Filesystem)";
ReadOnly => EROFS  ,             "Read only filesystem";
NotADir => ENOTDIR  ,           "Not a directory, expected directory";
IsDir => EISDIR     ,         "A directory, didn't expect a directory ";
DirNotEmpty => ENOTEMPTY,           "Directory not empty";
QuotaReached=> EDQUOT    ,          "Quota Reached";
NoSpace => ENOSPC    ,          "Out of space";
SymLoop => ELOOP   ,            "Too many levels of symbolic links";
TooMuchLinks => EMLINK ,             "Too many (hard) links";
CouldNotExec => ENOEXEC ,            "File Found, but could not be executed";
// => ELIBEXEC            " Cannot exec a shared library directly";
// => ELIBACC             "Can not access a needed shared library";
#[doc(alias="ENXIO")]
NonExistentIo => ENXIO   ,            "No such device or address";
NoTTY=> ENOTTY     ,         "Inappropriate ioctl for device";
NameTooLong => ENAMETOOLONG,     "File name is too long";

// => ENOANO           "No Anode";

NotRecoverable => ENOTRECOVERABLE,  "State not recoverable";

}
impl core::ops::Neg for Errno {
    type Output = i16;
    /// This will coercions [`Errno`] into the smallest
    fn neg(self) -> Self::Output {
        let r = self as i16;
        // Compile time check says Errno cannot be reach the bound
        unsafe { r.unchecked_neg() }
    }
}

pub trait ToErrno {
    /// Converts [`Self`] into [`Errno`].
    ///
    /// This is useful if you want self to be consumed for whatever
    fn into_errno(self) -> Errno
    where
        Self: Sized;
    /// Converts [`Self`] into [`Errno`]
    fn as_errno(&self) -> Errno;
}
impl ToErrno for Errno {
    /// Simple no-op so use of a [`ToErrno`]
    #[inline(always)]
    fn into_errno(self) -> Errno {
        self
    }
    #[inline(always)]
    fn as_errno(&self) -> Errno {
        *self
    }
}

unsafe impl crate::marker::UAbiBoundary for Errno {}

#[derive(Debug)]
pub struct FromIntError(());
impl ::core::error::Error for FromIntError {}
impl core::fmt::Display for FromIntError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("Invalid Value passed into TryFrom for Errno")
    }
}

unsafe impl crate::traits::IntoUserSpace for () {
    type Output = usize;

    fn into_userspace(self) -> Self::Output {
        0
    }
}

unsafe impl crate::traits::IntoUserSpace for Result<(), crate::error::Errno> {
    type Output = isize;
    #[expect(clippy::arithmetic_side_effects, reason = "-Errno won't panic")]
    fn into_userspace(self) -> Self::Output {
        match self {
            Ok(_) => 0,
            Err(e) => (-e) as isize,
        }
    }
}
