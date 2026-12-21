//! Core logic for Worth the Frames?.
//!
//! This crate is pure: no file, network or DOM access. It is compiled natively for the CLI
//! (and later the desktop app and server) and to `WebAssembly` for the browser app.
//!
//! Modules:
//!
//! - [`policy`]: side normalization, vote resolution and the tie rule
//!
//! Planned modules, added one milestone at a time:
//!
//! - `schema`: pack and report types
//! - `loader`: manifest validation and allowed-difference rules
//! - `metrics`: `PresentMon` CSV parsing and run statistics
//! - `report`: preset assembly and versioned export

pub mod policy;

/// Identifier of the comparison pack manifest format.
pub const PACK_SCHEMA: &str = "wtf.pack/v1";

/// Identifier of the exported report format.
pub const REPORT_SCHEMA: &str = "wtf.report/v1";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schema_identifiers_are_versioned() {
        assert!(PACK_SCHEMA.ends_with("/v1"));
        assert!(REPORT_SCHEMA.ends_with("/v1"));
    }
}
