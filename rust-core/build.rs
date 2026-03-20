fn main() {
    let crate_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let out_dir = std::env::var("OUT_DIR").unwrap();

    // Generate C header for iOS bridging
    if let Ok(bindings) = cbindgen::Builder::new()
        .with_crate(&crate_dir)
        .with_language(cbindgen::Language::C)
        .with_include_guard("RNRSA_H")
        .generate()
    {
        let header_path = std::path::Path::new(&out_dir)
            .join("../../../rnrsa.h");
        bindings.write_to_file(header_path);
    }
}
