fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        // oboe (C++ audio backend) leaves __cxa_pure_virtual, __gxx_personality_v0,
        // and libcxxabi typeinfo/vtable symbols undefined unless libc++_static and
        // libc++abi are linked into the cdylib.
        println!("cargo:rustc-link-lib=static=c++_static");
        println!("cargo:rustc-link-lib=static=c++abi");
        println!("cargo:rustc-cdylib-link-arg=-Wl,--no-undefined");
    }
}
