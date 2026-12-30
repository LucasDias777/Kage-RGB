fn main() {
    println!("cargo:rerun-if-changed=../../assets/brand/kage-rgb.ico");
    println!("cargo:rerun-if-changed=build.rs");
    let mut res = winresource::WindowsResource::new();
    res.set_icon("../../assets/brand/kage-rgb.ico");
    res.set("FileDescription", "Kage RGB (memória)");
    res.set("ProductName", "Kage RGB");
    res.set("CompanyName", "Lucas Dias");
    res.compile().expect("falha ao gravar o ícone e o nome no executável");
}
