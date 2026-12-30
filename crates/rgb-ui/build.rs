fn main() {
    let config = slint_build::CompilerConfiguration::new().with_style("fluent".into());
    slint_build::compile_with_config("ui/app.slint", config).expect("falha ao compilar a interface");
    println!("cargo:rerun-if-changed=../../assets/brand/kage-rgb.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/brand/kage-rgb.ico");
    res.set("FileDescription", "Kage RGB");
    res.set("ProductName", "Kage RGB");
    res.set("CompanyName", "Lucas Dias");
    res.compile().expect("falha ao gravar o ícone e o nome no executável");
}
