//! Embeds the Windows icon and version metadata (pattern from ../mesh, ADR-0005).

fn main() {
    println!("cargo:rerun-if-changed=packaging/windows/assets/gamepad.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winres::WindowsResource::new();
    res.set("ProductName", "Gamepad");
    res.set("FileDescription", "Gamepad / joystick tester");
    res.set("CompanyName", "odevsa");
    res.set("OriginalFilename", "gamepad.exe");
    let icon = std::path::Path::new("packaging/windows/assets/gamepad.ico");
    if icon.exists() {
        res.set_icon(&icon.to_string_lossy());
    } else {
        println!(
            "cargo:warning=packaging/windows/assets/gamepad.ico missing; run `just icons windows`"
        );
    }
    if let Err(e) = res.compile() {
        println!("cargo:warning=cannot embed Windows resources: {e}");
    }
}
