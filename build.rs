use std::{env, io};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=assets/icons/quick_launch.ico");

    // Cargo sets this variable for the target OS. The host OS is not relevant.
    if env::var_os("CARGO_CFG_WINDOWS").is_some() {
        // Explorer, shortcuts and pinned taskbar entries read the icon from the exe file.
        winresource::WindowsResource::new()
            .set_icon("assets/icons/quick_launch.ico")
            .compile()?;
    }
    Ok(())
}
