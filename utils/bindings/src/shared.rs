//! Definitions which are shared across multiple crates but cannot be dependent on due to
//! cross crate dependencies
//!
//! This allows you, if you need to access a function, like [`yield_now`], which is defined with the scheduler
//! but you are inside `oes-kernel-core`, which the scheduler depends on, you would have to use the
//! definition defined here to prevent a compilation error

/// Define a extern fn
///
/// # Safety
///
/// The signature must be correct
///
/// For `static`s that can mutated overtime
macro_rules! def_extern {
    () => {};
    (
        $(#[$attr:meta])*
        extern $abi:literal safe fn $name:ident($($v:ident : $t:ty ),*) $( -> $ret:ty )? ;


        $($other:tt)*
    ) => {
        unsafe extern $abi {
            $(#[$attr])*
            // https://llvm.org/docs/LangRef.html#linkage-types
            // Allows inlining and other optimizations
            //
            #[linkage = "available_externally"]
            pub safe fn $name( $(v : $t )* ) $( -> $ret)? ;
        }

        def_extern!( $($other)* );

    };
    (
        $(#[$attr:meta])*
        extern $abi:literal unsafe fn $name:ident($($v:ident : $t:ty ),*) $( -> $ret:ty )? ;


        $($other:tt)*
    ) => {
        unsafe extern $abi {
            $(#[$attr])*
            pub unsafe fn $name( $(v : $t )* ) $( -> $ret)? ;
        }

        def_extern!( $($other)* );

    };

    (
        $(#[$attr:meta])*
        extern $abi:literal fn $name:ident($($v:ident : $t:ty ),*) $( -> $ret:ty )? ;


        $($other:tt)*
    ) => {
        ::core::compile_error!(::core::concat!(
            "Please mark the function \"", ::core::stringify!($name),
            "(/* params */)\" with either \"safe\" or \"unsafe\""))

    };

    // Statics
    (
        $(#[$attr:meta])*
        extern $abi:literal static $(mut)? $name:ident : $ty:ty ;
    ) => {
        unsafe extern $abi {
            $(#[$attr])*
            pub safe static $name : $ty ;
        }
    };
    (
        $(#[$attr:meta])*
        extern $abi:literal static mut $name:ident : $ty:ty ;
    ) => {
        unsafe extern $abi {
            $(#[$attr])*
            pub safe static mut $name : $ty ;
        }
    };
    // Assume "Rust abi"
    (
        $(#[$attr:meta])*
        extern static $(mut)? $name:ident : $ty:ty ;
    ) => {
        unsafe extern "Rust" {
            $(#[$attr])*
            // We assume that for non-mut statics
            #[linkage = "available_externally"]
            pub static $name : $ty ;
        }
    };
    (
        $(#[$attr:meta])*
        extern static mut $name:ident : $ty:ty ;
    ) => {

        unsafe extern "Rust" {
            $(#[$attr])*
            pub static mut $name : $ty ;
        };
    }
}

def_extern! {
    /// Yield the current task to allow the scheduler take over
    ///
    /// Defined in `oes-sched`, read that doc for more info
    extern "Rust" safe fn yield_now();
    // extern "Rust" static foo: usize ;
}
