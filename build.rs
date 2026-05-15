fn main() {
    let vendor = "vendor/butteraugli";
    cc::Build::new()
        .cpp(true)
        .include(vendor)
        .file(format!("{vendor}/butteraugli/butteraugli.cc"))
        .file(format!("{vendor}/butteraugli/butteraugli_c_wrapper.cc"))
        .std("c++11")
        .cargo_warnings(false)
        .compile("butteraugli");
}
