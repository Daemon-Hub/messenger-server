use winres::WindowsResource;

fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").unwrap() == "windows" {
        let mut res = WindowsResource::new();
        res.set_icon("rust-logo.ico");
        res.compile()
            .expect("Не удалось скомпилировать ресурсы Windows");
    }
}
