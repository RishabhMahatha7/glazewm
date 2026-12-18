
use std::cell::RefCell;

use crate::{Dispatcher, Rect as PlatformRect};

use windows::{
    core::w,
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::Dwm::{
            DwmRegisterThumbnail,
            DwmUnregisterThumbnail,
            DwmUpdateThumbnailProperties,
            DWM_THUMBNAIL_PROPERTIES,
            DWM_TNP_RECTDESTINATION,
            DWM_TNP_VISIBLE,
        },
        UI::WindowsAndMessaging::{
            CreateWindowExW,
            DefWindowProcW,
            DestroyWindow,
            RegisterClassW,
            SetWindowPos,
            ShowWindow,
            WNDCLASSW,
            WS_EX_LAYERED,
            WS_EX_NOACTIVATE,
            WS_EX_TOOLWINDOW,
            WS_EX_TRANSPARENT,
            WS_POPUP,
            HWND_TOPMOST,
            SWP_NOACTIVATE,
            SWP_NOOWNERZORDER,
            SWP_SHOWWINDOW,
            SW_SHOWNA,
        },
    },
};

unsafe extern "system" fn overlay_window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn to_overlay_rect(
    rect: &PlatformRect,
    origin: &PlatformRect,
) -> RECT {
    RECT {
        left: rect.left - origin.left,
        top: rect.top - origin.top,
        right: rect.right - origin.left,
        bottom: rect.bottom - origin.top,
    }
}

fn to_windows_rect(rect: &PlatformRect) -> RECT {
    RECT {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}

fn translate_rect(rect: RECT, offset_x: i32, offset_y: i32) -> RECT {
    RECT {
        left: rect.left + offset_x,
        top: rect.top + offset_y,
        right: rect.right + offset_x,
        bottom: rect.bottom + offset_y,
    }
}

pub struct WorkspaceOverlay {
    hwnd: HWND,
}

impl WorkspaceOverlay {
    pub fn new(bounds: RECT) -> windows::core::Result<Self> {
        let class = WNDCLASSW {
            lpszClassName: w!("GlazeWorkspaceAnimationOverlay"),
            lpfnWndProc: Some(overlay_window_proc),
            ..Default::default()
        };

        unsafe {
            let _ = RegisterClassW(&raw const class);
        }

        let width = bounds.right - bounds.left;
        let height = bounds.bottom - bounds.top;

        let hwnd = unsafe {
            CreateWindowExW(
                WS_EX_LAYERED
                    | WS_EX_TRANSPARENT
                    | WS_EX_NOACTIVATE
                    | WS_EX_TOOLWINDOW,
                w!("GlazeWorkspaceAnimationOverlay"),
                w!("Glaze Workspace Animation"),
                WS_POPUP,
                bounds.left,
                bounds.top,
                width,
                height,
                None,
                None,
                class.hInstance,
                None,
            )
        };

        if hwnd.0 == 0 {
            return Err(windows::core::Error::from_win32());
        }

        if let Err(error) = unsafe {
            SetWindowPos(
                hwnd,
                HWND_TOPMOST,
                bounds.left,
                bounds.top,
                width,
                height,
                SWP_NOACTIVATE
                    | SWP_NOOWNERZORDER
                    | SWP_SHOWWINDOW,
            )
        } {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }

            return Err(error);
        }

        unsafe {
            ShowWindow(hwnd, SW_SHOWNA);
        }

        Ok(Self { hwnd })
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }

    pub fn add_thumbnail(
        &self,
        source: HWND,
        bounds: RECT,
    ) -> windows::core::Result<WorkspaceThumbnail> {
        if source.0 == 0 || source == self.hwnd {
            return Err(windows::core::Error::from_win32());
        }

        let thumbnail =
            unsafe { DwmRegisterThumbnail(self.hwnd, source)? };

        let result = unsafe {
            DwmUpdateThumbnailProperties(
                thumbnail,
                &DWM_THUMBNAIL_PROPERTIES {
                    dwFlags: DWM_TNP_RECTDESTINATION
                        | DWM_TNP_VISIBLE,
                    rcDestination: bounds,
                    fVisible: true.into(),
                    ..Default::default()
                },
            )
        };

        if let Err(error) = result {
            unsafe {
                let _ = DwmUnregisterThumbnail(thumbnail);
            }

            return Err(error);
        }

        Ok(WorkspaceThumbnail { thumbnail })
    }
}

impl Drop for WorkspaceOverlay {
    fn drop(&mut self) {
        unsafe {
            let _ = DestroyWindow(self.hwnd);
        }
    }
}

pub struct WorkspaceThumbnail {
    thumbnail: isize,
}

impl WorkspaceThumbnail {
    pub fn update(
        &self,
        rect: RECT,
        visible: bool,
    ) -> windows::core::Result<()> {
        let properties = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE,
            rcDestination: rect,
            fVisible: visible.into(),
            ..Default::default()
        };

        unsafe {
            DwmUpdateThumbnailProperties(
                self.thumbnail,
                &properties,
            )?;
        }

        Ok(())
    }
}

impl Drop for WorkspaceThumbnail {
    fn drop(&mut self) {
        unsafe {
            let _ = DwmUnregisterThumbnail(self.thumbnail);
        }
    }
}

struct WorkspaceThumbnailGroup {
    thumbnails: Vec<WorkspaceThumbnail>,
    destination_rects: Vec<RECT>,
}

impl WorkspaceThumbnailGroup {
    fn new() -> Self {
        Self {
            thumbnails: Vec::new(),
            destination_rects: Vec::new(),
        }
    }

    fn add_window(
        &mut self,
        overlay: &WorkspaceOverlay,
        source: HWND,
        bounds: RECT,
    ) -> windows::core::Result<()> {
        let thumbnail = overlay.add_thumbnail(source, bounds)?;

        self.thumbnails.push(thumbnail);
        self.destination_rects.push(bounds);

        Ok(())
    }

    fn update(
        &self,
        offset_x: i32,
        offset_y: i32,
    ) -> windows::core::Result<()> {
        for (thumbnail, original_rect) in self
            .thumbnails
            .iter()
            .zip(self.destination_rects.iter())
        {
            thumbnail.update(
                translate_rect(*original_rect, offset_x, offset_y),
                true,
            )?;
        }

        Ok(())
    }

    fn len(&self) -> usize {
        self.thumbnails.len()
    }
}

pub struct WorkspacePreview {
    // Groups are dropped before the overlay.
    outgoing: WorkspaceThumbnailGroup,
    incoming: WorkspaceThumbnailGroup,
    overlay: WorkspaceOverlay,
}

impl WorkspacePreview {
    pub fn new(bounds: RECT) -> windows::core::Result<Self> {
        Ok(Self {
            outgoing: WorkspaceThumbnailGroup::new(),
            incoming: WorkspaceThumbnailGroup::new(),
            overlay: WorkspaceOverlay::new(bounds)?,
        })
    }

    pub fn add_outgoing_window(
        &mut self,
        source: HWND,
        bounds: RECT,
    ) -> windows::core::Result<()> {
        self.outgoing.add_window(&self.overlay, source, bounds)
    }

    pub fn add_incoming_window(
        &mut self,
        source: HWND,
        bounds: RECT,
    ) -> windows::core::Result<()> {
        self.incoming.add_window(&self.overlay, source, bounds)
    }

    pub fn update(
        &self,
        outgoing_offset_x: i32,
        incoming_offset_x: i32,
    ) -> windows::core::Result<()> {
        self.outgoing.update(outgoing_offset_x, 0)?;
        self.incoming.update(incoming_offset_x, 0)?;

        Ok(())
    }

    pub fn thumbnail_count(&self) -> usize {
        self.outgoing.len() + self.incoming.len()
    }
}

thread_local! {
    static ACTIVE_PREVIEW: RefCell<Option<WorkspacePreview>> =
        const { RefCell::new(None) };
}

/// Displays a single workspace preview.
pub fn show_workspace_preview(
    dispatcher: &Dispatcher,
    bounds: PlatformRect,
    windows: &[(isize, PlatformRect)],
) -> crate::Result<()> {
    show_workspace_transition(
        dispatcher,
        bounds,
        windows,
        &[],
    )
}

/// Displays outgoing and incoming workspace compositions in one overlay.
pub fn show_workspace_transition(
    dispatcher: &Dispatcher,
    bounds: PlatformRect,
    outgoing_windows: &[(isize, PlatformRect)],
    incoming_windows: &[(isize, PlatformRect)],
) -> crate::Result<()> {
    let bounds_copy = bounds;
    let outgoing_copy = outgoing_windows.to_vec();
    let incoming_copy = incoming_windows.to_vec();

    dispatcher.dispatch_sync(move || {
        let mut preview =
            WorkspacePreview::new(to_windows_rect(&bounds_copy))?;

        for (handle, rect) in &outgoing_copy {
            preview.add_outgoing_window(
                HWND(*handle),
                to_overlay_rect(rect, &bounds_copy),
            )?;
        }

        for (handle, rect) in &incoming_copy {
            preview.add_incoming_window(
                HWND(*handle),
                to_overlay_rect(rect, &bounds_copy),
            )?;
        }

        ACTIVE_PREVIEW.with(|active| {
            *active.borrow_mut() = Some(preview);
        });

        Ok::<(), windows::core::Error>(())
    })??;

    Ok(())
}

/// Updates both workspace compositions independently.
pub fn update_workspace_transition(
    dispatcher: &Dispatcher,
    outgoing_offset_x: i32,
    incoming_offset_x: i32,
) -> crate::Result<()> {
    dispatcher.dispatch_sync(move || {
        ACTIVE_PREVIEW.with(|active| {
            let active = active.borrow();

            if let Some(preview) = active.as_ref() {
                preview.update(
                    outgoing_offset_x,
                    incoming_offset_x,
                )?;
            }

            Ok::<(), windows::core::Error>(())
        })
    })??;

    Ok(())
}

/// Compatibility update for a single workspace preview.
pub fn update_workspace_preview(
    dispatcher: &Dispatcher,
    offset_x: i32,
    offset_y: i32,
) -> crate::Result<()> {
    dispatcher.dispatch_sync(move || {
        ACTIVE_PREVIEW.with(|active| {
            let active = active.borrow();

            if let Some(preview) = active.as_ref() {
                preview.update(offset_x, offset_x)?;
                let _ = offset_y;
            }

            Ok::<(), windows::core::Error>(())
        })
    })??;

    Ok(())
}

/// Removes the active preview on the event-loop thread.
pub fn hide_workspace_preview(
    dispatcher: &Dispatcher,
) -> crate::Result<()> {
    dispatcher.dispatch_sync(|| {
        ACTIVE_PREVIEW.with(|active| {
            active.borrow_mut().take();
        });
    })?;

    Ok(())
}
