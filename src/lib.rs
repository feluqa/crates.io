//! Public foundational Rust package for the Feluqa ERP platform.
//!
//! Applications depend on Feluqa rather than selecting their own upstream
//! Laravel for Rust release. The existing framework API remains intact;
//! Feluqa's independently owned ERP packages build on this boundary.
#![no_implicit_prelude]
#![warn(missing_docs, unused_imports, unused_extern_crates)]

// Re-export the public upstream API deliberately: this is the migration
// boundary, not an implicit prelude imported into implementation modules.
pub use ::laravel::*;
