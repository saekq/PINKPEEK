fn main() {
    println!("cargo:rerun-if-changed=assets/pinkpeek.ico");
    winres::WindowsResource::new()
        .set_icon("assets/pinkpeek.ico")
        .set("ProductName", "PINKPEEK")
        .set("OriginalFilename", "PINKPEEK.exe")
        .compile()
        .expect("Windows resource compiler");
}
