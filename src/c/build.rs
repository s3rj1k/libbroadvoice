// The shared library has the C library's SONAME, so C programs linked
// against either load the other. Its exports are the #[no_mangle] items,
// the C library's public functions (checked against exports.txt by "make
// abi").
fn main() {
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os == "linux" {
        println!("cargo:rustc-cdylib-link-arg=-Wl,-soname,libbroadvoice.so.0");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
