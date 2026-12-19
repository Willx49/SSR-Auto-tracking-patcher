#![no_std]
#![feature(split_array)]
#![feature(allocator_api)]
#![feature(ascii_char)]
#![feature(format_args_nl)]
#![feature(slice_ptr_get)]
#![feature(slice_partition_dedup)]
#![feature(waker_getters)]
#![feature(noop_waker)]
#![allow(dead_code)]
#![deny(clippy::no_mangle_with_rust_abi)]
#![deny(improper_ctypes)]
#![deny(improper_ctypes_definitions)]

extern crate alloc;

mod game;
mod rando;
mod rvl_mem;
mod rvl_os;
mod system;
mod utils;

#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {{
        $crate::utils::printf::debug_print(format_args!($($arg)*));
    }};
}

#[macro_export]
macro_rules! println {
    () => {
        $crate::print!("\n")
    };
    ($($arg:tt)*) => {{
        $crate::utils::printf::debug_print(format_args_nl!($($arg)*));
    }};
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

// ---- Serveur reseau Wii (lecture memoire pour l'auto-tracker) ----
use crate::rando::networking::{ServerProgress, SOCK_STATUS};
use crate::utils::console::Console;
use core::fmt::Write;

static mut INIT_CONNECTION_TIMER: u8 = 255;

// Appelee une fois par image via net_hook_tramp (asm/patches/wii_network.asm)
#[no_mangle]
extern "C" fn net_frame_tick() {
    unsafe {
        if INIT_CONNECTION_TIMER == 0 {
            crate::rando::networking::run_net_init();
            INIT_CONNECTION_TIMER = 255;
        } else if !SOCK_STATUS.active {
            INIT_CONNECTION_TIMER -= 1;
        }
        display_socket_status();
    }
}

fn display_socket_status() {
    let status = unsafe { &SOCK_STATUS };
    if status.last_error_code != 0 {
        let mut console = Console::with_pos(0f32, 0f32);
        console.set_bg_color(0x00000055);
        console.set_font_color(0xFFFFFFFF);
        console.set_font_size(0.5f32);
        let _ = console.write_fmt(format_args!(
            "Reseau: erreur {} (reessaie plus tard)",
            status.last_error_code
        ));
        console.draw();
    } else if status.active && status.show_ip {
        let mut console = Console::with_pos(0f32, 0f32);
        console.set_bg_color(0x00000055);
        console.set_font_color(0xFFFFFFFF);
        console.set_font_size(0.5f32);
        let _ = console.write_fmt(format_args!("Tracker: IP de la Wii {}", status.ip));
        console.draw();
    }
}
