//! Launches the interactive AUI Component Gallery built on `crates/aui-nsh`.

#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "linux")]
use nsh_platform_linux as platform;
#[cfg(target_os = "macos")]
use nsh_platform_macos as platform;
#[cfg(target_os = "windows")]
use nsh_platform_windows as platform;

#[cfg(any(target_os = "linux", target_os = "macos", target_os = "windows"))]
fn main() -> impl std::process::Termination {
    env_logger::init();
    platform::run_app(
        platform::AppSource::Rust(platform::Root::of::<aui_example_nsh::App>()),
        platform::AppOptions {
            title: "Agentic UI — Component Gallery (aui-nsh)".to_owned(),
            #[cfg(any(target_os = "linux", target_os = "windows"))]
            app_id: "dev.agenticui.nsh.gallery".to_owned(),
            size: (1360, 860),
            ..Default::default()
        },
    )
}
