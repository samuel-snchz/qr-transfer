//! File transfer protocol module.
//!
//! Groups the components responsible for packet creation, data chunking,
//! integrity verification, and file reassembly.

pub mod chunk;
pub mod packet;
pub mod crc32;
pub mod reassembly;
