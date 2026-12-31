# Feluqa

> [!IMPORTANT]
> Feluqa's broader ecosystem includes a deterministic mathematical engine and
> other specialised software components, maintained in private repositories.
> These components are not distributed through this public crate.

Feluqa is a modular enterprise resource planning (ERP) platform designed to
bring business operations, information and workflows into a coherent system.
Its purpose is to help organizations manage their work through consistent,
interoperable modules rather than fragmented, isolated applications.

## Architecture

Feluqa is organized around a Rust foundation on which independently owned
ERP modules can be developed and integrated. The architectural direction is
to keep domain responsibilities clear, make business workflows reliable,
and provide consistent access to shared platform services.

The package published here is the foundational entry point of this platform.
The ERP modules themselves are not shipped in this initial release. This
package integrates Laravel for Rust 0.7.0 as one component of the technical
foundation, establishes Feluqa's public dependency boundary, and exposes the
upstream framework API and feature flags. Laravel retains its upstream
authorship and license.

## Application dependency

```toml
[dependencies]
feluqa = { version = "0.1", features = ["database-sqlite"] }
```

```rust
use ::feluqa::http::Request;
```

Laravel's procedural macros currently generate paths rooted at
`::laravel`. Until a compatible upstream macro path is available, existing
applications can transparently depend on the facade under that existing
dependency alias:

```toml
[dependencies]
laravel = { package = "feluqa", version = "0.1", features = ["database-sqlite"] }
```

Alternatively, applications using the Feluqa dependency name may declare
`extern crate feluqa as laravel;` at each consuming crate root when upstream
macros require that path. This is a compatibility boundary, not a second
dependency on Laravel.

## License

This Feluqa package is provided under the Eclipse Public License 2.0 (EPL-2.0).
See LICENSE. The independent Laravel for Rust dependency retains its own
upstream license and attribution.
