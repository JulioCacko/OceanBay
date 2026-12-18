fn main() {
    cc::Build::new().file("src/guard.c").compile("vwe_guard");
    println!("cargo:rerun-if-changed=src/guard.c");
}
