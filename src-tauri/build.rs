fn main() {
    tauri_build::build();
    let os = std::env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if os != "macos" {
        return;
    }
    println!("cargo:rerun-if-changed=native/dictionary_helper.m");
    cc::Build::new()
        .file("native/dictionary_helper.m")
        .flag("-fobjc-arc")
        .flag("-fmodules")
        .flag("-F/System/Library/Frameworks/CoreServices.framework/Frameworks")
        .flag("-framework")
        .flag("Foundation")
        .flag("-framework")
        .flag("CoreServices")
        .flag("-framework")
        .flag("DictionaryServices")
        .compile("dictionary_helper");
}
