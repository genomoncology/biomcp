//! Print the hosted refresh allow-list, one source and bundle name per line.
use std::io::{self, Write};

fn main() -> io::Result<()> {
    let mut out = io::stdout().lock();
    for bundle in biomcp_query::sources::hosted_bundles() {
        let (spec, name, _) = bundle.declaration();
        let source: &str = spec.source.into();
        writeln!(out, "{source}\t{name}")?;
    }
    Ok(())
}
