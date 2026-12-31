fn main() {
    println!(
        "cargo:rustc-link-search=native={}",
        std::env::var("PAINT_DIR").unwrap()
    );
    println!("cargo:rustc-link-lib=dylib=Painter");
    println!("cargo:rustc-link-arg=-Wl,-rpath,@executable_path");
    println!("cargo:rerun-if-env-changed=PAINT_DIR");
}
