fn main() {
    let config = slint_build::CompilerConfiguration::new()
        .with_style("fluent-dark".into());
    slint_build::compile_with_config("ui/shell.slint", config)
        .expect("Failed to compile Slint UI (ui/shell.slint)");

    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.set("ProductName", "WRM - Windows Replacement Manager");
        res.set("FileDescription", "WRM v1 Beta Minimal Windows Shell & Utility Suite");
        res.set("CompanyName", "M Networks Global");
        res.set("FileVersion", "1.0.0.0");
        res.set("ProductVersion", "1.0.0-beta");
        res.set("LegalCopyright", "Copyright (c) 2026 M Networks Global");
        res.compile().expect("Failed to embed Windows icon & version resource");
    }
}
