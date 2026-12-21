//! Command-line tool for building and linting comparison packs.
//!
//! Subcommands (`lint`, `build`) arrive with the loader milestone.

fn main() {
    println!(
        "wtf {} (pack schema {}, report schema {})",
        env!("CARGO_PKG_VERSION"),
        wtf_core::PACK_SCHEMA,
        wtf_core::REPORT_SCHEMA,
    );
}
