#![deny(clippy::inline_asm_x86_intel_syntax)]
use core::{
    fmt::{self, Debug},
    marker::PhantomData,
};
pub(crate) mod interrupts;
pub mod mem;
pub mod paging;
pub mod vga;

/// The current Interrupt Descriptor Table
///
/// # Sync-ness
/// There is none currently.
///
/// The default value has an empty table
static mut IDT: interrupts::Idt = interrupts::Idt::empty();

/// Initialize
///
/// # SAFETY
/// This should only be called once. Multiple calls can
/// ng hardware and have internal states be inconstant
/// or corrupted
#[rustfmt::skip]
pub unsafe fn init_hardware() {
    // SAFETY: The caller that this function is only called once
    // which that the 
    // says this should only be called once, and we aren't
    // referencing or mutating the global mut anywhere else  
    #[expect(static_mut_refs)] // ^^^^^^^^^^^^^^^^^^^^^^^
    unsafe {
        IDT = interrupts::Idt::new();
        IDT.load();
    }


}
/// Enters [real mode] temporary then enters back into [Protected Mode]
///
///
/// # SAFETY
///
/// [real mode]: https://wiki.osdev.org/Real_Mode#Switching_from_Protected_Mode_to_Real_Mode
/// [Protected Mode]:https://wiki.osdev.org/Protected_Mode
unsafe fn enter_real_mode<F: FnOnce()>(func: F) {
    x86_64::instructions::bochs_breakpoint();
}
unsafe extern "C" fn __x86_store_multiboot2(ptr: *const ()) {}

core::arch::global_asm! {
    "",
// https://www.gnu.org/software/grub/manual/multiboot/multiboot.pdf

".set ALIGN,     1<<0",
".set MEMINFO,   1<<1", /* Memory Map*/
".set FLAGS,     ALIGN|MEMINFO",
".set MAGIC,     0x1BADB002", /* Magic */
".set CHECKSUM, -(MAGIC + FLAGS)",
".section .multiboot",
".align 4",
".long MAGIC",
".long FLAGS",
".long CHECKSUM",
/*
* multiboot standard does not define a value for esp.
*
* This allocates room for a small stack then allocating 16384 bytes
*
* This also allows the stack to be 16 bit aligned
*/

".section .bss",
".align 16",
"stack_bottom:",
".skip 16384", // 16 KiB
"stack_top:",
options(att_syntax)
}

/// The start function called by the bootloader
///
/// on x86-64 we use [multiboot 2 specification] currently
///
/// # Calling
///
/// > Please note this assumes you have read the necessary documentation of multiboot 2, and is primarily
/// > used as a brief overview as well if any thing differs, like a different protocol is used
///    
/// to ensure that is used by a multiboot compliant bootloader, it first checks if it has the correct magic number of `0x36D76289` inside `EAX`
/// register   
///
///
/// # Safety
///
/// Isn't called in rust code and is called a total of **once** by the bootloader
///  
///
/// [multiboot 2 specification]:https://www.gnu.org/software/grub/manual/multiboot2/multiboot.html
#[unsafe(no_mangle)]
#[unsafe(naked)]
#[deprecated = "Shouldn't be called by Rust code, read functions safety section"]
unsafe extern "custom" fn _start() {
    core::arch::naked_asm! {


        /*
        * We are currently in 32-bit protected mode on x86
        *
        * Interrupts and paging are disabled
        *
        */
        "mov stack_top(%rip), %esp",
        // A Multiboot2-compliant bootloader provides an information structure when the kernel boots
        // A pointer is stored in EBX, while the magic number is stored in
        // EAX
        "cmpl $0xE85250D6, %eax",
        "jne .L3",
        "mov -16(%ebx), %rdi", // %rdi is first param of C-abi

        "call {mboot}",
    ".L3:",

        // Initialize paging, and segmentation interrupts will be enabled inside
        // kernel_main
        "call {kernel_main}",
        "cli", // disable all non maskable
    "1:",

        "hlt",
        "jmp 1b",

    // Set the size of the _start symbol to the current location '.' minus its start.
    // This is useful when debugging or when call tracing is implemented (and used with gdb)
    //
    // For some reason, this isn't seen as correct on x86-64-unknown-uefi target but
    // on the -none target it is?
    #[cfg(not(target_os = "uefi"))]
    ".size _start, . - _start",
    mboot = sym __x86_store_multiboot2,
    kernel_main = sym crate::start_kernel,
    options(att_syntax)
        }
}
/// Is a breakpoint
#[inline(always)]
#[expect(clippy::undocumented_unsafe_blocks)]
pub fn breakpoint() {
    cfg_if::cfg_if! {
        if #[cfg(breakpoint_type = "bochs")] {

            unsafe {core::arch::asm!("xchgw %bx, %bx",options(nomem, nostack, preserves_flags,att_syntax))};
        } else { // a pseudo breakpoint
            unsafe {core::arch::asm!("1: jmp 1b",options(nomem, nostack, preserves_flags,att_syntax))}
        }
    }
}

pub mod unwind;

#[derive(Clone, Default)]
#[repr(transparent)]
pub struct Registers([RegistersInner; 1]);
#[derive(Clone, Default, Debug)]
#[repr(C)]
#[cfg(target_arch = "x86_64")]
pub struct RegistersInner {
    pub rbx: usize,
    pub rsp: usize,
    pub rbp: usize,
    pub r12: usize,
    pub r13: usize,
    pub r14: usize,
    pub r15: usize,
    pub rip: usize,
}
impl core::ops::Deref for Registers {
    type Target = RegistersInner;
    #[inline]
    fn deref(&self) -> &Self::Target {
        // SAFETY: index is only
        unsafe { self.0.get_unchecked(0) }
    }
}

pub trait ValidPortValue: crate::__private::Sealed {
    #[doc(hidden)]
    unsafe fn __private_write(port: u16, val: Self);
    #[doc(hidden)]
    unsafe fn __private_read(port: u16) -> Self;
}
pub type PortNum = u16;
pub trait PortOp: crate::__private::Sealed + Copy {}
pub trait WritePortOp: PortOp {}
pub trait ReadPortOp: PortOp {}
#[derive(Debug, Default, Hash, Clone, Copy)]
pub struct WritePort;
#[derive(Debug, Default, Hash, Clone, Copy)]
pub struct ReadPort;
#[derive(Debug, Default, Hash, Clone, Copy)]
pub struct ReadWritePort;

impl crate::__private::Sealed for WritePort {}
impl crate::__private::Sealed for ReadPort {}
impl crate::__private::Sealed for ReadWritePort {}

impl WritePortOp for WritePort {}
impl ReadPortOp for ReadPort {}
impl WritePortOp for ReadWritePort {}
impl ReadPortOp for ReadWritePort {}
impl PortOp for ReadWritePort {}
impl PortOp for ReadPort {}
impl PortOp for WritePort {}

impl From<ReadWritePort> for ReadPort {
    fn from(_: ReadWritePort) -> Self {
        ReadPort
    }
}
impl From<ReadWritePort> for WritePort {
    fn from(_: ReadWritePort) -> Self {
        WritePort
    }
}
#[repr(transparent)]
#[derive(Clone, Hash)]
pub struct Port<T: ValidPortValue, Operation: PortOp = ReadWritePort> {
    port: PortNum,
    _marker: PhantomData<T>,
    _op: PhantomData<Operation>,
}

macro_rules! impl_port {
    (
        $($ty:ty => ($in_inst:literal, $out_inst:literal, $reg:tt)),* $(,)?
    ) => {
        $(
            impl crate::__private::Sealed for $ty {}
            impl ValidPortValue for $ty {
                #[doc(hidden)]
                #[inline]
                unsafe fn __private_write(port: u16, val: Self) {
                    unsafe {
                        core::arch::asm!(
                            $out_inst,
                            in($reg) val,
                            in("dx") port,
                            options(att_syntax, nomem, nostack, preserves_flags)
                        );
                    }
                }

                #[doc(hidden)]
                #[inline]
                unsafe fn __private_read(port: u16) -> Self {
                    let val: $ty;
                    unsafe {
                        core::arch::asm!(
                            $in_inst,
                            out($reg) val,
                            in("dx") port,
                            options(att_syntax, nomem, nostack, preserves_flags)
                        );
                    }
                    val
                }
            }
        )*
    };
}

impl_port!(
    u8  => ("inb %dx, %al",  "outb %al, %dx",  "al"),
    u16 => ("inw %dx, %ax",  "outw %ax, %dx",  "ax"),
    u32 => ("inl %dx, %eax", "outl %eax, %dx", "eax"),
);
impl<T: ValidPortValue> Port<T, ReadWritePort> {
    /// Makes a Port with a given port number
    #[inline]
    pub const fn new(port: PortNum) -> Port<T, ReadWritePort> {
        Port::new_in(port, ReadWritePort)
    }
}
impl<T: ValidPortValue, Operation: PortOp> Port<T, Operation> {
    #[inline]
    pub const fn new_in(port: PortNum, op: Operation) -> Port<T, Operation> {
        Port {
            port,
            _marker: PhantomData,
            _op: PhantomData,
        }
    }
}

impl<T: ValidPortValue, Op: WritePortOp> Port<T, Op> {
    #[doc(alias = "outl")]
    #[doc(alias = "outb")]
    #[doc(alias = "outw")]
    pub unsafe fn write(&mut self, val: T) {
        unsafe { T::__private_write(self.port, val) }
    }
}

impl<T: ValidPortValue, Op: ReadPortOp> Port<T, Op> {
    #[doc(alias = "inl")]
    #[doc(alias = "inb")]
    #[doc(alias = "inw")]
    /// Reads with the given port
    ///
    /// # Safety
    ///
    /// acts the same a volatile memory and can change
    pub unsafe fn read(&self) -> T {
        // SAFETY: this is a helper for generic stuff
        // Safety requirements are the same as for the caller
        unsafe { T::__private_read(self.port) }
    }
}

/// Kill the kernel, no backtrace, nothing
#[rustfmt::skip]
#[track_caller] // even with no panics, useful for debugging
pub fn die() -> ! {
    let inter = core::pin::pin!(x86_64::structures::idt::InterruptDescriptorTable::new());
    // SAFETY: we never return so it's never returned and we pin it in memory so it's never moved
    // within the short lifetime
    unsafe {inter.load_unsafe();}
    unsafe {
        core::arch::asm!{
            "cli", // disable interrupts
            "int3", // trigger breakpoint, which goes #GP -> #GP -> #DF -> Triple Fault
        options(att_syntax,nostack )
        };
        
        
    }
    // We loop here to better ensure
    loop{
            unsafe {core::arch::asm!{
            "hlt",
    
            options(att_syntax,nostack )}
        };
        }
}
