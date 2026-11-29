use std::env;
extern crate cc;

fn main() {
    let target = env::var("TARGET").expect("cargo should have set $TARGET");
    if !target.contains("-macos")
        && !target.contains("-windows")
        && !target.contains("-redox")
        && cfg!(not(any(feature = "wayland", feature = "x11")))
    {
        panic!("Mindestens eines der Features x11 oder wayland muss aktiv sein");
    }

    for source in [
        "src/native/macosx/MacMiniFB.m",
        "src/native/macosx/OSXWindow.h",
        "src/native/macosx/OSXWindow.m",
        "src/native/macosx/OSXWindowFrameView.h",
        "src/native/macosx/OSXWindowFrameView.m",
        "src/native/macosx/shared_data.h",
        "src/native/posix/scalar.c",
    ] {
        println!("cargo:rerun-if-changed={}", source);
    }

    if target.contains("darwin") {
        cc::Build::new()
            .flag("-mmacosx-version-min=10.11")
            .file("src/native/macosx/MacMiniFB.m")
            .file("src/native/macosx/OSXWindow.m")
            .file("src/native/macosx/OSXWindowFrameView.m")
            .compile("libminifb_native.a");
        println!("cargo:rustc-link-lib=framework=Metal");
        println!("cargo:rustc-link-lib=framework=MetalKit");
    } else if !target.contains("windows") {
        cc::Build::new()
            .file("src/native/posix/scalar.c")
            .opt_level(3)
            .compile("libscalar.a")
    }
}
