//! PL011 UART Driver for AArch64 `virt` machine in QEMU.
//! The PL011 UART is memory mapped. For QEMU's `virt` board, the UART0 base address is `0x09000000`.

use core::fmt;
use spin::Mutex;

/// The base address for the PL011 UART on the QEMU AArch64 `virt` machine.
const UART0_BASE: usize = 0x09000000;

/// Data register offset
const UART0_DR: usize = UART0_BASE;
/// Flag register offset
const UART0_FR: usize = UART0_BASE + 0x018;

/// Transmit FIFO full flag in the Flag Register
const UART0_FR_TXFF: u32 = 1 << 5;

/// PL011 UART representation
pub struct Uart;

impl Uart {
    /// Write a single byte to the UART
    pub fn write_byte(&mut self, byte: u8) {
        // Wait until the UART has space in the transmit FIFO
        // Safety: We are simply reading the flag register. Since this is device memory, 
        // volatile read is necessary to prevent compiler optimization.
        unsafe {
            let fr = UART0_FR as *const u32;
            while core::ptr::read_volatile(fr) & UART0_FR_TXFF != 0 {}
        }

        // Write the byte to the data register
        // Safety: Writing to device memory for memory mapped IO.
        unsafe {
            let dr = UART0_DR as *mut u8;
            core::ptr::write_volatile(dr, byte);
        }
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        for byte in s.bytes() {
            // Replace \n with \r\n for serial console line endings to look correct
            if byte == b'\n' {
                self.write_byte(b'\r');
            }
            self.write_byte(byte);
        }
        Ok(())
    }
}

pub static WRITER: Mutex<Uart> = Mutex::new(Uart);

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => ($crate::uart::_print(format_args!($($arg)*)));
}

#[macro_export]
macro_rules! println {
    () => ($crate::print!("\n"));
    ($($arg:tt)*) => ($crate::print!("{}\n", format_args!($($arg)*)));
}

#[doc(hidden)]
pub fn _print(args: fmt::Arguments) {
    use core::fmt::Write;
    WRITER.lock().write_fmt(args).unwrap();
}
