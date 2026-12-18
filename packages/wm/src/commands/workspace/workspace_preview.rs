
use anyhow::Result;
use wm_platform::{NativeWindow, NativeWindowWindowsExt, Rect};

use crate::{
    models::Workspace,
    traits::{CommonGetters, WindowGetters},
};

/// Collects the native handles and frames of all windows
/// belonging to a workspace.
pub fn collect_workspace_windows(
    workspace: &Workspace,
) -> Result<Vec<(isize, Rect)>> {
    let mut windows = Vec::new();

    for container in workspace.self_and_descendants() {
        let Ok(window) = container.as_window_container() else {
            continue;
        };

        let native = window.native();
        let handle = native.hwnd().0;

        if handle == 0 {
            continue;
        }

        let frame = native.frame()?;

        windows.push((handle, frame));
    }

    Ok(windows)
}
