//! Main library of the visual file transfer system.
//!
//! Declares and exposes the core modules responsible for file transfer,
//! QR code communication, packet handling, and data integrity.

pub mod protocol;
pub mod qr;
pub mod camera;
pub mod display;
pub mod ack;
