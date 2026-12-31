//! Public facade type and macro compatibility checks.
#![no_implicit_prelude]
#![warn(missing_docs, unused_imports, unused_extern_crates)]

extern crate feluqa as laravel;

use ::laravel::http::StatusCode;
use ::std::assert_eq;
use ::std::convert::Into;

#[test]
fn upstream_status_types_are_exposed() {
    assert_eq!(StatusCode::OK.as_u16(), 200);
}

/// A small request contract using an upstream procedural macro.
#[laravel::input]
#[validate(anyone)]
pub struct ProbeInput {
    #[validate(required, max_length(24))]
    label: ::std::string::String,
}

#[test]
fn upstream_macros_resolve_the_facade_alias() {
    let input = ProbeInput {
        label: "Feluqa".into(),
    };
    assert_eq!(input.label, "Feluqa");
}
