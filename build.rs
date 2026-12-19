fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");

    // Solo se compila el recurso cuando el objetivo es Windows (normalmente en
    // un runner de Windows con MSVC y rc.exe).
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("FileDescription", "rustdown-edit");
        res.set("ProductName", "rustdown-edit");
        res.set("LegalCopyright", "Copyright (c) 2026 ivanimatrix");
        res.set(
            "Comments",
            "Editor Markdown WYSIWYG multiplataforma escrito en Rust",
        );
        res.compile()
            .expect("no se pudo compilar el recurso de Windows con el icono");
    }
}
