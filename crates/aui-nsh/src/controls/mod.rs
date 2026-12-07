//! Layer 1 production controls (`#[cfg(feature = "controls")]`).
//!
//! All v1.0 controls follow the AUI Builder contract:
//! - Implement `IntoElement`
//! - Read theme reactively via `use_aui_theme()` (zero `dark: Signal<bool>` threading)
//! - Accept `IntoReactive<T>` for dynamic props
//! - Compose `nsh-base 0.8.1` headless engines for keyboard/accessibility/virtualization

pub mod basic;
pub mod choice;
pub mod command;
pub mod input;
pub mod overlay_ui;
pub mod select;
#[cfg(feature = "workspace")]
pub mod split_pane;
pub mod tabs;
pub mod toast;
pub mod virtual_list;

pub use basic::*;
pub use choice::*;
pub use command::*;
pub use input::*;
pub use overlay_ui::*;
pub use select::*;
#[cfg(feature = "workspace")]
pub use split_pane::*;
pub use tabs::*;
pub use toast::*;
pub use virtual_list::*;
