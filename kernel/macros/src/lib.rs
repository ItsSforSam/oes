use syn::parse_macro_input;
pub(crate) mod concat_ident;
pub(crate) mod doc_alias;
mod syscall;

extern crate proc_macro;
extern crate self as oes_kernel_core;
// use syn::Expr
/// Mark function as a syscall
///
/// # Requirements
/// * Marked [`unsafe`]- This is used as a sort of for an unsafe block [See Safety](#safety)
///
///
/// # Safety
/// * This is called once per-syscall
/// * The proper parameters of proper type, and return type is given
///
/// # Example
///
/// ```Rust,no_test
/// #use oes_kernel_core::prelude::*;
///
/// #[syscall]
/// async extern "C" unsafe fn fork(caller:Task)->Result<pid_t,Errno>{
/// // The most amazing implementation, you won't believe it!
/// }
/// ```
///
/// Even allows you to neglect a return if
/// ```Rust,no_test
///
/// #use oes_kernel_core::prelude::*;
///
/// #[syscall]
/// async extern "C" unsafe fn exit(caller:Task, status:u32){
/// // We the quickest exit function in the west
/// }
///
/// ```
///
/// [`unsafe`]: <https://doc.rust-lang.org/std/keyword.unsafe.html>
#[proc_macro_attribute]
pub fn syscall(
    _attr: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    let item = syn::parse_macro_input!(item as syscall::SyscallItem);

    match syscall::syscall_impl(item) {
        Ok(tt) => tt.into(),
        Err(e) => e.into_compile_error().into(),
    }
}

/// Concatenate two identifiers.
///
/// This is useful in macros that need to declare or reference items
/// with names starting with a fixed prefix and ending in a user specified name.
/// The resulting identifier has the span of the second argument.
#[proc_macro]
pub fn concat_idents(input: proc_macro::TokenStream) -> proc_macro::TokenStream {
    concat_ident::concat_idents(parse_macro_input!(input)).into()
}

/// This is a helper for [`macro_rules!`] needing a [`#[doc(alias= ... )]`]
///
/// This allows you
///
///
/// [`macro_rules!`]: <https://doc.rust-lang.org/rust-by-example/macros.html>
/// [`#[doc(alias= ... )]`]: <https://doc.rust-lang.org/rustdoc/advanced-features.html#add-aliases-for-an-item-in-documentation-search>
#[doc(hidden)]
#[proc_macro_attribute]
pub fn stringify_doc_alias(
    alias: proc_macro::TokenStream,
    item: proc_macro::TokenStream,
) -> proc_macro::TokenStream {
    doc_alias::doc_alias(parse_macro_input!(alias), parse_macro_input!(item)).into()
}
