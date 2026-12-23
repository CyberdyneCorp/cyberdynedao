//! Signing certificates and printing them, for courses and learning paths alike.

mod fonts;
mod pdf;
mod signer;

pub use pdf::render;
pub use signer::{Ed25519Signer, HmacSigner, UnavailableSigner, select_signer};
