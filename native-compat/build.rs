fn main() {
    let root = std::env::var("CARGO_MANIFEST_DIR").expect("缺少项目目录");
    println!("cargo:rerun-if-changed=app.manifest");
    println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
    println!("cargo:rustc-link-arg=/MANIFESTINPUT:{root}/app.manifest");
    println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS,6.01");
}
