
#[cfg(target_os = "windows")]
#[path = "windows/mod.rs"]
mod platform;

#[cfg(target_os = "macos")]
#[path = "macos/mod.rs"]
mod platform;

pub(crate) use platform::*;

#[cfg(target_os = "windows")]
pub use platform::{
    hide_workspace_preview,
    show_workspace_preview,
    show_workspace_transition,
    update_workspace_preview,
    update_workspace_transition,
    WorkspaceOverlay,
    WorkspaceThumbnail,
};

#[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
compile_error!("The platform you're compiling for is not supported.");
