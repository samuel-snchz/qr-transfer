//! Application entry point.
//!
//! Initializes the application, configures the required components,
//! and starts the file transfer process in sender or receiver mode.

use qr_transfer::protocol::crc32::crc32;
use sysinfo::System;

fn main() {
    let mut sys = System::new();

    sys.refresh_memory();

    let total_mem = sys.total_memory();
    let mut available_mem = sys.available_memory();
    let mut used_mem = sys.used_memory();

    println!("{}", total_mem);

    loop{
        sys.refresh_memory();

        available_mem = sys.available_memory();
        used_mem = sys.used_memory();

        println!("RAM available : {} GB", available_mem);
        println!("RAM used      : {} GB", used_mem);
        //println!("{}", crc32(b"hello"));
    }
}
