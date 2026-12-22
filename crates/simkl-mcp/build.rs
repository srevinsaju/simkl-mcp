//! Rebuilds the crate when a language is added to `locales/`: the macro that
//! embeds the files only makes cargo watch the ones it has already seen.

fn main() {
    println!("cargo:rerun-if-changed=locales");
}
