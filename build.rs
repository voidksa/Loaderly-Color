fn main() -> std::io::Result<()> {
    println!("cargo:rerun-if-changed=loaderly.ico");
    winres::WindowsResource::new()
        .set_icon("loaderly.ico")
        .set("ProductName", "Loaderly Color")
        .set("FileDescription", "Loaderly Color")
        .set("CompanyName", "Loaderly")
        .compile()
}
