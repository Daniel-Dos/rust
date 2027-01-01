fn main() {
    println!("cargo:rerun-if-changed=native/armazem_nativo.c");
    cc::Build::new()
        .file("native/armazem_nativo.c")
        .warnings(true)
        .compile("armazem_nativo");
}
