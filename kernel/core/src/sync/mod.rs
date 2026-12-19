//! Provides sync primitives
pub mod mutex;

/// This is used for any sync primitives that aren't implemented manually
///
/// This will have you yield to the scheduler, essentially saying
/// "I did all I can do, someone else can go"
///
/// This is better then just spinning as it will just take longer
///
/// # Example
///
/// ```Rust
/// use oes_kernel_core::sync::YieldStrategy
/// use spin::once::Once;
/// #struct Foo;
///
/// static Once<Foo,YieldStrategy> = Once::new();
///
/// ```
pub struct YieldStrategy;

impl spin::RelaxStrategy for YieldStrategy {
    fn relax() {
        oes_sys::shared::yield_now()
    }
}
