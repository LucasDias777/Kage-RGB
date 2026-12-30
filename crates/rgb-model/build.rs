//! Compila os programas da placa de vídeo junto com o resto: o aplicativo não precisa do compilador para abrir.

use std::path::Path;

use windows::Win32::Graphics::Direct3D::Fxc::{D3DCOMPILE_OPTIMIZATION_LEVEL3, D3DCOMPILE_WARNINGS_ARE_ERRORS, D3DCompile};
use windows::Win32::Graphics::Direct3D::ID3DBlob;
use windows::core::PCSTR;

fn bytes(blob: &ID3DBlob) -> &[u8] {
    // O bloco pertence ao COM e vive enquanto `blob` viver.
    unsafe { std::slice::from_raw_parts(blob.GetBufferPointer().cast(), blob.GetBufferSize()) }
}

fn main() {
    let source = std::fs::read("src/shader.hlsl").expect("shader.hlsl");
    println!("cargo::rerun-if-changed=src/shader.hlsl");
    let out = std::env::var("OUT_DIR").unwrap();
    for (entry, target) in [
        ("solid_vs", "vs_5_0"),
        ("solid_ps", "ps_5_0"),
        ("glass_ps", "ps_5_0"),
        ("mask_ps", "ps_5_0"),
        ("name_ps", "ps_5_0"),
        ("screen_vs", "vs_5_0"),
        ("resolve_ps", "ps_5_0"),
        ("down_ps", "ps_5_0"),
        ("up_ps", "ps_5_0"),
        ("final_ps", "ps_5_0"),
    ] {
        let (name, kind) = (format!("{entry}\0"), format!("{target}\0"));
        let (mut code, mut errors) = (None, None);
        let result = unsafe {
            D3DCompile(
                source.as_ptr().cast(),
                source.len(),
                PCSTR(c"shader.hlsl".as_ptr().cast()),
                None,
                None,
                PCSTR(name.as_ptr()),
                PCSTR(kind.as_ptr()),
                D3DCOMPILE_OPTIMIZATION_LEVEL3 | D3DCOMPILE_WARNINGS_ARE_ERRORS,
                0,
                &mut code,
                Some(&mut errors),
            )
        };
        if result.is_err() {
            panic!("{entry}: {}", errors.map(|e| String::from_utf8_lossy(bytes(&e)).into_owned()).unwrap_or_default());
        }
        std::fs::write(Path::new(&out).join(format!("{entry}.cso")), bytes(&code.unwrap())).unwrap();
    }
}
