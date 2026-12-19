/// The max size kernel space
pub const MAX_SIZE: usize = 4096 * 4;

// @TODO: impliment this
// pub(crate) static CORE: CoreAllocator = CoreAllocator(spin::lazylock::LazyLock::new(|| {}));
// #[derive(Debug)]
pub(crate) struct CoreAllocator(
    spin::lazylock::LazyLock<AllocImpl, oes_kernel_core::sync::YieldStrategy>,
);

impl CoreAllocator {}

/// The actual implementation of
struct AllocImpl {}

// These are used to implement the allocators, but is internal and should be used directly

impl !core::alloc::GlobalAlloc for CoreAllocator {}
impl !core::alloc::Allocator for CoreAllocator {}
impl !core::alloc::GlobalAlloc for AllocImpl {}
impl !core::alloc::Allocator for AllocImpl {}
