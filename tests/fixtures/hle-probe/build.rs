fn main() {
    println!("cargo:rustc-link-arg-cdylib=/DELAYLOAD:ocean-bay-probe-delayed.dll");
    println!("cargo:rustc-link-lib=delayimp");
}
