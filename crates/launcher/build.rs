// Copyright (c) 2026 JOJIN JOHN. All rights reserved. See LICENSE.
fn main() {
    slint_build::compile("ui/app.slint").expect("Slint UI compilation failed");

    #[cfg(target_os = "windows")]
    {
        if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
            let mut res = winresource::WindowsResource::new();
            res.set_icon("assets/uniemu.ico");
            res.set("ProductName", "UniEmu");
            res.set("FileDescription", "UniEmu Game Console Launcher");
            res.set("CompanyName", "JOJIN JOHN");
            res.set("LegalCopyright", "Copyright (c) JOJIN JOHN");
            if let Err(err) = res.compile() {
                println!("cargo:warning=winresource failed: {err}");
            }
        }
    }
}
