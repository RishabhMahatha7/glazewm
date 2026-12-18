
use anyhow::Context;
use tracing::{info, warn};

use super::activate_workspace;
use crate::{
    commands::{
        container::set_focused_descendant,
        workspace::deactivate_workspace,
    },
    models::WorkspaceTarget,
    traits::CommonGetters,
    user_config::UserConfig,
    wm_state::WmState,
};

#[cfg(target_os = "windows")]
use crate::{
    animations::WorkspaceTransition,
    commands::workspace::collect_workspace_windows,
};

#[cfg(target_os = "windows")]
use wm_platform::show_workspace_transition;

/// Focuses a workspace by a given target.
///
/// This target can be a workspace name, the most recently focused
/// workspace, the next workspace, the previous workspace, or the workspace
/// in a given direction from the currently focused workspace.
///
/// The workspace will be activated if it isn't already active.
pub fn focus_workspace(
    target: WorkspaceTarget,
    state: &mut WmState,
    config: &UserConfig,
) -> anyhow::Result<()> {
    let focused_workspace = state
        .focused_container()
        .and_then(|focused| focused.workspace())
        .context("No workspace is currently focused.")?;

    let (target_workspace_name, target_workspace) =
        state.workspace_by_target(&focused_workspace, target, config)?;

    let target_workspace = match target_workspace {
        Some(_) => anyhow::Ok(target_workspace),
        _ => match target_workspace_name {
            Some(name) => {
                activate_workspace(Some(&name), None, state, config)?;
                Ok(state.workspace_by_name(&name))
            }
            _ => Ok(None),
        },
    }?;

    if let Some(target_workspace) = target_workspace {
        info!("Focusing workspace: {target_workspace}");

        let displayed_workspace = target_workspace
            .monitor()
            .and_then(|monitor| monitor.displayed_workspace())
            .context("No workspace is currently displayed.")?;

        #[cfg(target_os = "windows")]
        {
            if displayed_workspace.id() != target_workspace.id() {
                let origin_monitor = displayed_workspace.monitor();
                let target_monitor = target_workspace.monitor();

                if let (Some(origin_monitor), Some(target_monitor)) =
                    (origin_monitor, target_monitor)
                {
                    if origin_monitor.native() == target_monitor.native() {
                        let bounds = origin_monitor.native_properties().bounds;
                        let width = bounds.width();

                        let origin_index = config.workspace_config_index(
                            &displayed_workspace.config().name,
                        );

                        let target_index = config.workspace_config_index(
                            &target_workspace.config().name,
                        );

                        let direction = match (origin_index, target_index) {
                            (Some(origin), Some(destination)) => {
                                if destination > origin {
                                    -1
                                } else {
                                    1
                                }
                            }
                            _ => -1,
                        };

                        let outgoing =
                            collect_workspace_windows(&displayed_workspace)?;
                        let incoming =
                            collect_workspace_windows(&target_workspace)?;

                        let _ = wm_platform::hide_workspace_preview(
                            &state.dispatcher,
                        );

                        match show_workspace_transition(
                            &state.dispatcher,
                            bounds,
                            &outgoing,
                            &incoming,
                        ) {
                            Ok(()) => {
                                state.workspace_transition =
                                    Some(WorkspaceTransition::new(
                                        width,
                                        direction,
                                    ));
                            }
                            Err(error) => {
                                state.workspace_transition = None;
                                warn!(
                                    "Failed to start workspace transition: {:?}",
                                    error
                                );
                            }
                        }
                    }
                }
            }
        }

        let container_to_focus = target_workspace
            .descendant_focus_order()
            .next()
            .unwrap_or_else(|| target_workspace.clone().into());

        set_focused_descendant(&container_to_focus, None);
        state.pending_sync.queue_focus_change();

        state
            .pending_sync
            .queue_container_to_redraw(displayed_workspace)
            .queue_container_to_redraw(target_workspace);

        let workspace_to_destroy =
            state.workspaces().into_iter().find(|workspace| {
                !workspace.config().keep_alive
                    && !workspace.has_children()
                    && !workspace.is_displayed()
            });

        if let Some(workspace) = workspace_to_destroy {
            deactivate_workspace(workspace, state)?;
        }

        state.recent_workspace_name = Some(focused_workspace.config().name);
        state.pending_sync.queue_cursor_jump();
    }

    Ok(())
}
