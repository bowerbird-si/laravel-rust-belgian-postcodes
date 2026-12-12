//! Checks whether the repository's README and user guides sit next to the crate so their Rust code
//! blocks run as doctests during workspace testing. Packaged crates ship without `../../docs/`.

use std::path::Path;

const GUIDES: [&str; 6] = [
    "../../README.md",
    "../../docs/index.md",
    "../../docs/getting-started.md",
    "../../docs/cookbook.md",
    "../../docs/migrating-from-php.md",
    "../../docs/troubleshooting.md",
];

fn main() {
    println!("cargo::rustc-check-cfg=cfg(user_docs)");

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if GUIDES.iter().all(|guide| root.join(guide).is_file()) {
        for guide in GUIDES {
            println!("cargo::rerun-if-changed={guide}");
        }
        println!("cargo::rustc-cfg=user_docs");
    }
}
