//! Asynchronous networking primitives for YUNQUE.
//!
//! This crate currently provides TCP, UDP, system-resolver DNS and HTTP(S) client support.

pub mod dns;
pub mod http;
pub mod tcp;
pub mod udp;

pub use yunque_core::{Result, YunqueError};
