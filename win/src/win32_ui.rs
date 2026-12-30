#![cfg(windows)]
#![deny(unreachable_patterns)]

use std::cell::RefCell;
use std::collections::HashSet;
use std::ptr;
use std::sync::mpsc::{self, Receiver};
use std::thread;

use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Controls::{WM_MOUSEHOVER, WM_MOUSELEAVE};
use windows_sys::Win32::UI::HiDpi::{
    GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    ReleaseCapture, SetCapture, TrackMouseEvent, TME_HOVER, TME_LEAVE, TRACKMOUSEEVENT, VK_ESCAPE,
};
use windows_sys::Win32::UI::Shell::{
    SHQueryUserNotificationState, ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_INFO,
    NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIIF_WARNING, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NIM_SETVERSION, NOTIFYICONDATAW, NOTIFYICON_VERSION_4, QUNS_BUSY, QUNS_PRESENTATION_MODE,
    QUNS_RUNNING_D3D_FULL_SCREEN,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use crate::gauge::{
    build_tooltip, desired_size, group_rows, pct_text, render_square_icon_bgra, Axis, Canvas,
    Metrics, TextMeasurer,
};
use crate::model::{build_rows_and_errors, Row, Usage};
use crate::palette::{
    parse_hex_rgb, semver_is_newer, ACCENT_ORANGE, APP_VERSION, BG_DETAIL, BG_GAUGE,
    BG_SETTINGS_CARD, BG_SETTINGS_OUTER, BLUE_ON, BORDER_SUBTLE, FG_DIM, FG_MUTED, FG_PRIMARY,
    HAIRLINE, SAVED_GREEN, SWITCH_OFF,
};
use crate::providers;
use crate::providers::http::default_client;
use crate::providers::updater::{download_and_verify_installer, launch_installer_detached};
use crate::settings::{DraftSettings, Presence, SettingsStore};

const CLASS_CONTROLLER: &str = "AIUsageBarometerSingletonClass";
const CLASS_FLOAT: &str = "AIUsageBarometerFloatClass";
const CLASS_DETAIL: &str = "AIUsageBarometerDetailClass";
const CLASS_SETTINGS: &str = "AIUsageBarometerSettingsClass";
const CLASS_FIRSTRUN: &str = "AIUsageBarometerFirstRunClass";
const CLASS_TASKBAR: &str = "AIUsageBarometerTaskbarClass";
const CLASS_TOOLTIP: &str = "AIUsageBarometerTooltipClass";
const MUTEX_NAME: &str = "Local\\AtlasAssociates.AIUsageBarometer.Singleton";
const RUN_KEY_PATH: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN_VALUE_NAME: &str = "AIUsageBarometer";

const WM_AIB_TRAY: u32 = WM_APP + 1;
const WM_AIB_USAGE_READY: u32 = WM_APP + 2;
const WM_AIB_SHOW_DETAIL: u32 = WM_APP + 3;
const WM_AIB_UPDATE_DONE: u32 = WM_APP + 4;
const WM_AIB_QUIT: u32 = WM_APP + 5;

const TIMER_REFRESH: usize = 1;
const TIMER_FULLSCREEN: usize = 2;
const TIMER_SNAP: usize = 3;
const TIMER_SAVED_CLOSE: usize = 4;

const TRAY_ICON_ID: u32 = 1;
const NIN_SELECT: u32 = 0x0400;
const NIN_KEYSELECT: u32 = 0x0401;

#[derive(Clone)]
struct HitZone {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    action: HitAction,
}

#[derive(Clone)]
enum HitAction {
    Toggle(String),
    SetInterval(u32),
    ToggleLogin,
    Save,
    Update,
    Details,
    Refresh,
    Quit,
    CloseDetail,
    PickFirstRun(&'static str),
}

struct AppState {
    hinstance: HINSTANCE,
    store: SettingsStore,
    hwnd_ctrl: HWND,
    hwnd_float: HWND,
    hwnd_detail: HWND,
    hwnd_settings: HWND,
    hwnd_firstrun: HWND,
    hwnd_taskbar: HWND,
    hwnd_tooltip: HWND,

    tray_added: bool,
    tray_hicon: HICON,
    taskbar_icon_big: HICON,
    taskbar_icon_small: HICON,

    last_usage: Option<Usage>,
    rows: Vec<Row>,
    errors: Vec<String>,
    update_available: bool,
    latest_version: String,

    is_refreshing: bool,
    pending_force: bool,
    is_updating: bool,
    attempted_update_version: String,
    warned: HashSet<String>,

    usage_rx: Option<Receiver<Usage>>,
    update_rx: Option<Receiver<Result<String, String>>>,
    draft: DraftSettings,
    saved_flash: bool,
    settings_hits: Vec<HitZone>,
    detail_hits: Vec<HitZone>,
    firstrun_hits: Vec<HitZone>,
    firstrun_shown: bool,

    // Drag state for floating bar / detail window
    float_dragging: bool,
    float_moved: bool,
    float_drag_cursor: POINT,
    float_drag_origin: POINT,
    float_hovering: bool,

    detail_dragging: bool,
    detail_drag_cursor: POINT,
    detail_drag_origin: POINT,
}

thread_local! {
    static STATE: RefCell<Option<Box<AppState>>> = const { RefCell::new(None) };
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn copy_wide_trunc(dst: &mut [u16], s: &str) {
    dst.fill(0);
    let max_units = dst.len().saturating_sub(1);
    let mut idx = 0;
    for ch in s.chars() {
        let mut buf = [0u16; 2];
        let enc = ch.encode_utf16(&mut buf);
        if idx + enc.len() > max_units {
            break;
        }
        dst[idx..idx + enc.len()].copy_from_slice(enc);
        idx += enc.len();
    }
}

fn window_scale(hwnd: HWND) -> f32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        1.0
    } else {
        (dpi as f32 / 96.0).clamp(1.0, 3.0)
    }
}

fn make_font(px: f32, bold: bool) -> HFONT {
    let face = to_wide("Segoe UI");
    let weight = if bold { FW_SEMIBOLD } else { FW_NORMAL } as i32;
    unsafe {
        CreateFontW(
            -(px.round().max(8.0) as i32),
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            CLIP_DEFAULT_PRECIS as u32,
            ANTIALIASED_QUALITY as u32,
            DEFAULT_PITCH as u32,
            face.as_ptr(),
        )
    }
}

struct GdiMeasurer {
    hdc: HDC,
}

impl GdiMeasurer {
    fn new() -> Self {
        let hdc = unsafe { CreateCompatibleDC(ptr::null_mut()) };
        Self { hdc }
    }
}

impl Drop for GdiMeasurer {
    fn drop(&mut self) {
        if !self.hdc.is_null() {
            unsafe { DeleteDC(self.hdc) };
        }
    }
}

impl TextMeasurer for GdiMeasurer {
    fn measure_width(&self, text: &str, font_px: f32, bold: bool) -> f32 {
        if text.is_empty() || self.hdc.is_null() {
            return 0.0;
        }
        let hfont = make_font(font_px, bold);
        let old = unsafe { SelectObject(self.hdc, hfont as HGDIOBJ) };
        let w_text = to_wide(text);
        let mut sz = SIZE { cx: 0, cy: 0 };
        unsafe {
            GetTextExtentPoint32W(self.hdc, w_text.as_ptr(), (w_text.len() - 1) as i32, &mut sz);
            SelectObject(self.hdc, old);
            DeleteObject(hfont as HGDIOBJ);
        }
        sz.cx as f32
    }
}

/// Renders text onto a scratch white-on-black DIB and composites glyph alpha onto `canvas`.
/// Avoids Win32 GDI's zero-alpha corruption inside `UpdateLayeredWindow`.
fn draw_canvas_text(
    canvas: &mut Canvas,
    text: &str,
    x: f32,
    y: f32,
    font_px: f32,
    bold: bool,
    color: (u8, u8, u8, u8),
) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let measurer = GdiMeasurer::new();
    let tw = measurer.measure_width(text, font_px, bold);
    let w = (tw.ceil() as u32).saturating_add(4);
    let h = (font_px * 1.45).ceil() as u32;
    if w == 0 || h == 0 {
        return 0.0;
    }

    let mut bmi: BITMAPINFO = unsafe { core::mem::zeroed() };
    bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w as i32;
    bmi.bmiHeader.biHeight = -(h as i32); // top-down
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = ptr::null_mut();
    let hdc = unsafe { CreateCompatibleDC(ptr::null_mut()) };
    if hdc.is_null() {
        return tw;
    }
    let hbmp = unsafe { CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0) };
    if hbmp.is_null() || bits.is_null() {
        unsafe { DeleteDC(hdc) };
        return tw;
    }
    let old_bmp = unsafe { SelectObject(hdc, hbmp as HGDIOBJ) };
    let hfont = make_font(font_px, bold);
    let old_font = unsafe { SelectObject(hdc, hfont as HGDIOBJ) };
    unsafe {
        SetBkMode(hdc, TRANSPARENT as i32);
        SetTextColor(hdc, 0x00FF_FFFF); // pure white glyph mask on zeroed black DIB
        let w_text = to_wide(text);
        TextOutW(hdc, 0, 0, w_text.as_ptr(), (w_text.len() - 1) as i32);
        GdiFlush();
        let slice = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize);
        canvas.composite_glyph_mask(slice, w, h, x.round() as i32, y.round() as i32, color);
        SelectObject(hdc, old_font);
        SelectObject(hdc, old_bmp);
        DeleteObject(hfont as HGDIOBJ);
        DeleteObject(hbmp as HGDIOBJ);
        DeleteDC(hdc);
    }
    tw
}

fn present_layered(hwnd: HWND, canvas: &Canvas, pos: Option<(i32, i32)>) {
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    if w <= 0 || h <= 0 {
        return;
    }
    let screen_dc = unsafe { GetDC(ptr::null_mut()) };
    let mem_dc = unsafe { CreateCompatibleDC(screen_dc) };
    let mut bmi: BITMAPINFO = unsafe { core::mem::zeroed() };
    bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h; // top-down
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;
    let mut bits: *mut core::ffi::c_void = ptr::null_mut();
    let hbmp = unsafe { CreateDIBSection(mem_dc, &bmi, DIB_RGB_COLORS, &mut bits, ptr::null_mut(), 0) };
    if !hbmp.is_null() && !bits.is_null() {
        unsafe {
            ptr::copy_nonoverlapping(canvas.pixels.as_ptr(), bits as *mut u8, canvas.pixels.len());
            let old = SelectObject(mem_dc, hbmp as HGDIOBJ);
            let mut size = SIZE { cx: w, cy: h };
            let mut src_pt = POINT { x: 0, y: 0 };
            let blend = BLENDFUNCTION {
                BlendOp: AC_SRC_OVER as u8,
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: AC_SRC_ALPHA as u8,
            };
            let dst_pt = pos.map(|(x, y)| POINT { x, y });
            let dst_ptr = dst_pt.as_ref().map(|p| p as *const POINT).unwrap_or(ptr::null());
            UpdateLayeredWindow(
                hwnd,
                screen_dc,
                dst_ptr,
                &mut size,
                mem_dc,
                &mut src_pt,
                0,
                &blend,
                ULW_ALPHA,
            );
            SelectObject(mem_dc, old);
            DeleteObject(hbmp as HGDIOBJ);
        }
    }
    unsafe {
        DeleteDC(mem_dc);
        ReleaseDC(ptr::null_mut(), screen_dc);
    }
}

fn create_hicon_from_canvas(canvas: &Canvas) -> HICON {
    let w = canvas.width as i32;
    let h = canvas.height as i32;
    let mut bmi: BITMAPINFO = unsafe { core::mem::zeroed() };
    bmi.bmiHeader.biSize = core::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = w;
    bmi.bmiHeader.biHeight = -h;
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut core::ffi::c_void = ptr::null_mut();
    let hcolor = unsafe {
        CreateDIBSection(
            ptr::null_mut(),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits,
            ptr::null_mut(),
            0,
        )
    };
    if hcolor.is_null() || bits.is_null() {
        return ptr::null_mut();
    }
    unsafe {
        ptr::copy_nonoverlapping(canvas.pixels.as_ptr(), bits as *mut u8, canvas.pixels.len());
    }
    let mask_len = ((w + 7) / 8 * h) as usize;
    let mask_bytes = vec![0u8; mask_len];
    let hmask = unsafe { CreateBitmap(w, h, 1, 1, mask_bytes.as_ptr() as *const core::ffi::c_void) };
    let info = ICONINFO {
        fIcon: 1,
        xHotspot: 0,
        yHotspot: 0,
        hbmMask: hmask,
        hbmColor: hcolor,
    };
    let icon = unsafe { CreateIconIndirect(&info) };
    unsafe {
        if !hmask.is_null() {
            DeleteObject(hmask as HGDIOBJ);
        }
        DeleteObject(hcolor as HGDIOBJ);
    }
    icon
}

fn is_open_at_login() -> bool {
    if let Some(pfn) = crate::providers::updater::msix_package_family_name() {
        let subkey = to_wide(&format!(
            r"Software\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData\{pfn}\AIUsageBarometerStartup"
        ));
        let name = to_wide("State");
        let mut hkey = ptr::null_mut();
        if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) } != 0
        {
            return false;
        }
        let mut ty: u32 = 0;
        let mut state_val: u32 = 0;
        let mut size: u32 = core::mem::size_of::<u32>() as u32;
        let rc = unsafe {
            RegQueryValueExW(
                hkey,
                name.as_ptr(),
                ptr::null(),
                &mut ty,
                (&mut state_val as *mut u32).cast::<u8>(),
                &mut size,
            )
        };
        unsafe { RegCloseKey(hkey) };
        return rc == 0 && ty == REG_DWORD && size == 4 && state_val == 2;
    }

    let subkey = to_wide(RUN_KEY_PATH);
    let name = to_wide(RUN_VALUE_NAME);
    let mut hkey = ptr::null_mut();
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, subkey.as_ptr(), 0, KEY_READ, &mut hkey) } != 0 {
        return false;
    }
    let rc = unsafe {
        RegQueryValueExW(
            hkey,
            name.as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            ptr::null_mut(),
            ptr::null_mut(),
        )
    };
    unsafe { RegCloseKey(hkey) };
    rc == 0
}

fn set_open_at_login(enabled: bool) {
    if crate::providers::updater::is_msix_packaged() {
        if enabled != is_open_at_login() {
            let verb = to_wide("open");
            let uri = to_wide("ms-settings:startupapps");
            unsafe {
                ShellExecuteW(
                    ptr::null_mut(),
                    verb.as_ptr(),
                    uri.as_ptr(),
                    ptr::null(),
                    ptr::null(),
                    SW_SHOWNORMAL,
                );
            }
        }
        return;
    }

    let subkey = to_wide(RUN_KEY_PATH);
    let name = to_wide(RUN_VALUE_NAME);
    let mut hkey = ptr::null_mut();
    if unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            ptr::null(),
            0,
            KEY_WRITE,
            ptr::null(),
            &mut hkey,
            ptr::null_mut(),
        )
    } != 0
    {
        return;
    }
    if enabled {
        if let Ok(exe) = std::env::current_exe() {
            let val = format!("\"{}\"", exe.display());
            let w = to_wide(&val);
            unsafe {
                RegSetValueExW(
                    hkey,
                    name.as_ptr(),
                    0,
                    REG_SZ,
                    w.as_ptr() as *const u8,
                    (w.len() * 2) as u32,
                );
            }
        }
    } else {
        unsafe {
            RegDeleteValueW(hkey, name.as_ptr());
        }
    }
    unsafe { RegCloseKey(hkey) };
}

fn monitor_work_area(hwnd: HWND) -> RECT {
    let hmon = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    let mut mi: MONITORINFO = unsafe { core::mem::zeroed() };
    mi.cbSize = core::mem::size_of::<MONITORINFO>() as u32;
    if !hmon.is_null() && unsafe { GetMonitorInfoW(hmon, &mut mi) } != 0 {
        return mi.rcWork;
    }
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 1920,
        bottom: 1040,
    };
    unsafe {
        SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut rc as *mut RECT as *mut core::ffi::c_void, 0);
    }
    rc
}

fn fullscreen_active() -> bool {
    let mut state = 0i32;
    if unsafe { SHQueryUserNotificationState(&mut state) } == 0 {
        if state == QUNS_RUNNING_D3D_FULL_SCREEN || state == QUNS_PRESENTATION_MODE || state == QUNS_BUSY {
            return true;
        }
    }
    let fg = unsafe { GetForegroundWindow() };
    if fg.is_null() {
        return false;
    }
    let mut fg_rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetWindowRect(fg, &mut fg_rc) } == 0 {
        return false;
    }
    let hmon = unsafe { MonitorFromWindow(fg, MONITOR_DEFAULTTOPRIMARY) };
    let mut mi: MONITORINFO = unsafe { core::mem::zeroed() };
    mi.cbSize = core::mem::size_of::<MONITORINFO>() as u32;
    if unsafe { GetMonitorInfoW(hmon, &mut mi) } == 0 {
        return false;
    }
    // Exclude desktop/shell windows
    let shell_wnd = unsafe { GetShellWindow() };
    if fg == shell_wnd {
        return false;
    }
    fg_rc.left <= mi.rcMonitor.left
        && fg_rc.top <= mi.rcMonitor.top
        && fg_rc.right >= mi.rcMonitor.right
        && fg_rc.bottom >= mi.rcMonitor.bottom
}

fn clamp_float_window(state: &mut AppState) {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetWindowRect(state.hwnd_float, &mut rc) } == 0 {
        return;
    }
    let w = (rc.right - rc.left).max(1);
    let h = (rc.bottom - rc.top).max(1);
    let work = monitor_work_area(state.hwnd_float);
    let margin = (12.0 * window_scale(state.hwnd_float)).round() as i32;
    let x = rc.left.clamp(work.left + margin, (work.right - w - margin).max(work.left + margin));
    let y = rc.top.clamp(work.top + margin, (work.bottom - h - margin).max(work.top + margin));
    if x != rc.left || y != rc.top {
        unsafe {
            SetWindowPos(
                state.hwnd_float,
                HWND_TOPMOST,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        state.store.write("float_x", &x.to_string());
        state.store.write("float_y", &y.to_string());
    }
}

fn snap_float_to_edges(state: &mut AppState) {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    if unsafe { GetWindowRect(state.hwnd_float, &mut rc) } == 0 {
        return;
    }
    let scale = window_scale(state.hwnd_float);
    let margin = (12.0 * scale).round() as i32;
    let pull = (28.0 * scale).round() as i32;
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let work = monitor_work_area(state.hwnd_float);

    let mut x = rc.left;
    let mut y = rc.top;
    if (rc.left - work.left).abs() < pull {
        x = work.left + margin;
    }
    if (rc.right - work.right).abs() < pull {
        x = work.right - w - margin;
    }
    if (rc.top - work.top).abs() < pull {
        y = work.top + margin;
    }
    if (rc.bottom - work.bottom).abs() < pull {
        y = work.bottom - h - margin;
    }
    if x != rc.left || y != rc.top {
        unsafe {
            SetWindowPos(
                state.hwnd_float,
                HWND_TOPMOST,
                x,
                y,
                0,
                0,
                SWP_NOSIZE | SWP_NOACTIVATE,
            );
        }
        state.store.write("float_x", &x.to_string());
        state.store.write("float_y", &y.to_string());
    }
}

fn render_float(state: &AppState) {
    let scale = window_scale(state.hwnd_float);
    let m = Metrics::float();
    let measurer = GdiMeasurer::new();
    let (w, h) = desired_size(
        Axis::Grouped,
        &m,
        &state.rows,
        &state.errors,
        state.update_available,
        &measurer,
        scale,
    );
    let mut canvas = Canvas::new(w, h);
    canvas.fill_round_rect(0.0, 0.0, w as f32, h as f32, m.corner * scale, BG_GAUGE);

    let pad = m.pad * scale;
    let gap = m.gap * scale;
    let row_h = m.row_h * scale;
    let bar_w = m.bar_w * scale;
    let bar_h = m.bar_h * scale;
    let font_px = m.font_size * scale;
    let mut left_x = pad;

    if state.update_available {
        canvas.draw_update_arrow(left_x, h as f32 * 0.5 - 5.5 * scale, scale);
        left_x += 14.0 * scale;
    }

    let gs = group_rows(&state.rows);
    let mut service_col = 0.0f32;
    for (svc, _) in &gs {
        service_col = service_col.max(measurer.measure_width(svc, font_px, false));
    }

    let total_h = ((gs.len() + state.errors.len()) as f32) * row_h;
    let mut y = (h as f32 - total_h) * 0.5;

    for (svc, items) in &gs {
        let cy = y + row_h * 0.5;
        let ty = cy - font_px * 0.70;
        draw_canvas_text(&mut canvas, svc, left_x, ty, font_px, false, FG_DIM);
        let mut x = left_x + service_col + 8.0 * scale;
        for r in items {
            x += draw_canvas_text(&mut canvas, &r.label, x, ty, font_px, false, FG_PRIMARY)
                + 4.0 * scale;
            canvas.draw_battery_bar(x, cy - bar_h * 0.5, bar_w, bar_h, r.left, r.color, scale);
            x += bar_w;
            if r.pct {
                x += 4.0 * scale;
                let t = pct_text(r, m.pct_suffix);
                x += draw_canvas_text(&mut canvas, &t, x, ty, font_px, false, FG_PRIMARY);
            }
            x += gap;
        }
        y += row_h;
    }

    for err in &state.errors {
        let ty = y + (row_h - font_px * 1.4) * 0.5;
        draw_canvas_text(&mut canvas, err, left_x, ty, font_px, false, ACCENT_ORANGE);
        y += row_h;
    }

    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe { GetWindowRect(state.hwnd_float, &mut rc) };
    present_layered(state.hwnd_float, &canvas, Some((rc.left, rc.top)));
}

fn render_detail(state: &mut AppState) {
    state.detail_hits.clear();
    let scale = window_scale(state.hwnd_detail);
    let m = Metrics::panel();
    let measurer = GdiMeasurer::new();
    let (cw, ch) = desired_size(
        Axis::Vertical,
        &m,
        &state.rows,
        &state.errors,
        state.update_available,
        &measurer,
        scale,
    );
    let header_h = 28.0 * scale;
    let w = cw.max((260.0 * scale) as u32);
    let h = (ch as f32 + header_h).ceil() as u32;

    let mut canvas = Canvas::new(w, h);
    canvas.fill_round_rect(0.0, 0.0, w as f32, h as f32, m.corner * scale, BG_DETAIL);
    canvas.stroke_round_rect(0.5, 0.5, w as f32 - 1.0, h as f32 - 1.0, m.corner * scale, 1.0, BORDER_SUBTLE);

    let pad = m.pad * scale;
    draw_canvas_text(
        &mut canvas,
        "AI Usage",
        pad,
        8.0 * scale,
        12.0 * scale,
        true,
        FG_MUTED,
    );

    let close_size = 20.0 * scale;
    let close_x = w as f32 - pad - close_size * 0.7;
    let close_y = 6.0 * scale;
    draw_canvas_text(&mut canvas, "×", close_x + 4.0 * scale, close_y - 1.0 * scale, 14.0 * scale, false, FG_MUTED);
    state.detail_hits.push(HitZone {
        x: close_x - 4.0 * scale,
        y: close_y - 4.0 * scale,
        w: close_size + 8.0 * scale,
        h: close_size + 8.0 * scale,
        action: HitAction::CloseDetail,
    });

    canvas.draw_hline(pad, header_h, w as f32 - pad * 2.0, HAIRLINE);

    let left = pad;
    let right = w as f32 - pad;
    let row_h = m.row_h * scale;
    let bar_w = m.bar_w * scale;
    let bar_h = m.bar_h * scale;
    let font_px = m.font_size * scale;
    let small_px = m.small_size * scale;

    let mut lw = 0.0f32;
    for r in &state.rows {
        let lbl = format!("{} {}", r.service, r.label);
        lw = lw.max(measurer.measure_width(&lbl, font_px, false));
    }

    let mut y = header_h + pad * 0.5;
    for r in &state.rows {
        let has_note = !r.resets.is_empty();
        let cy = y + if has_note { row_h * 0.36 } else { row_h * 0.5 };
        let ty = cy - font_px * 0.70;
        let lbl = format!("{} {}", r.service, r.label);
        draw_canvas_text(&mut canvas, &lbl, left, ty, font_px, false, FG_PRIMARY);
        canvas.draw_battery_bar(left + lw + 8.0 * scale, cy - bar_h * 0.5, bar_w, bar_h, r.left, r.color, scale);
        if r.pct {
            let t = pct_text(r, true);
            let tw = measurer.measure_width(&t, font_px, false);
            draw_canvas_text(&mut canvas, &t, right - tw, ty, font_px, false, FG_PRIMARY);
        }
        if has_note {
            draw_canvas_text(
                &mut canvas,
                &format!("recovers in {}", r.resets),
                left,
                y + row_h * 0.58,
                small_px,
                false,
                FG_DIM,
            );
        }
        y += row_h;
    }

    for err in &state.errors {
        draw_canvas_text(&mut canvas, err, left, y + 6.0 * scale, font_px, false, ACCENT_ORANGE);
        y += row_h;
    }

    present_layered(state.hwnd_detail, &canvas, None);
}

fn render_settings(state: &mut AppState) {
    state.settings_hits.clear();
    let scale = window_scale(state.hwnd_settings);
    let w = (328.0 * scale).round() as u32;
    let has_update = state.update_available && !state.latest_version.is_empty();
    let h = ((if has_update { 668.0 } else { 628.0 }) * scale).round() as u32;

    let mut canvas = Canvas::new(w, h);
    canvas.fill_round_rect(0.0, 0.0, w as f32, h as f32, 12.0 * scale, BG_SETTINGS_OUTER);
    canvas.stroke_round_rect(0.5, 0.5, w as f32 - 1.0, h as f32 - 1.0, 12.0 * scale, 1.0, BORDER_SUBTLE);

    let pad_x = 12.0 * scale;
    let card_w = w as f32 - pad_x * 2.0;
    let mut y = 10.0 * scale;

    let draw_card = |c: &mut Canvas, y_start: f32, height: f32| {
        c.fill_round_rect(pad_x, y_start, card_w, height, 10.0 * scale, BG_SETTINGS_CARD);
        c.stroke_round_rect(pad_x, y_start, card_w, height, 10.0 * scale, 1.0, BORDER_SUBTLE);
    };

    // Card 1: Claude / Codex / Gemini
    let card1_h = (36.0 + 32.0 + 32.0) * 3.0 * scale;
    draw_card(&mut canvas, y, card1_h);

    let services = [
        ("Claude", "#C66D28", "claude_on", "c5", "c5p", "c7", "c7p"),
        ("Codex", "#1A8BA6", "codex_on", "cx5", "cx5p", "cx7", "cx7p"),
        ("Gemini", "#158F6A", "gemini_on", "gm5", "gm5p", "gm7", "gm7p"),
    ];

    for (idx, (title, hex, pkey, k5, k5p, k7, k7p)) in services.iter().enumerate() {
        if idx > 0 {
            canvas.draw_hline(pad_x, y, card_w, HAIRLINE);
        }
        let parent_on = state.draft.get(pkey);
        let row_h = 36.0 * scale;
        let mid_y = y + row_h * 0.5;
        let dot_rgb = parse_hex_rgb(hex);
        canvas.fill_circle(pad_x + 16.5 * scale, mid_y, 4.5 * scale, (dot_rgb.0, dot_rgb.1, dot_rgb.2, 255));
        draw_canvas_text(
            &mut canvas,
            title,
            pad_x + 28.0 * scale,
            mid_y - 9.0 * scale,
            13.0 * scale,
            true,
            if parent_on { FG_PRIMARY } else { FG_MUTED },
        );
        canvas.draw_pill_switch(pad_x + card_w - 54.0 * scale, mid_y, parent_on, false, false, scale);
        state.settings_hits.push(HitZone {
            x: pad_x,
            y,
            w: card_w,
            h: row_h,
            action: HitAction::Toggle((*pkey).to_string()),
        });
        y += row_h;

        for (label, wkey, pct_key) in [("5h", k5, k5p), ("1w", k7, k7p)] {
            canvas.draw_hline(pad_x + 28.0 * scale, y, card_w - 28.0 * scale, HAIRLINE);
            let ch_h = 32.0 * scale;
            let cmid = y + ch_h * 0.5;
            let on = parent_on && state.draft.get(wkey);
            let pct_on = state.draft.get(pct_key);
            let active_pct = on && pct_on;

            let label_col = if on {
                FG_PRIMARY
            } else {
                (FG_MUTED.0, FG_MUTED.1, FG_MUTED.2, if parent_on { 215 } else { 115 })
            };
            draw_canvas_text(
                &mut canvas,
                label,
                pad_x + 28.0 * scale,
                cmid - 8.0 * scale,
                12.0 * scale,
                on,
                label_col,
            );

            // % badge toggle
            let px = pad_x + card_w - 92.0 * scale;
            let py = cmid - 9.5 * scale;
            let pw = 32.0 * scale;
            let ph = 19.0 * scale;
            let pill_bg = if active_pct {
                (BLUE_ON.0, BLUE_ON.1, BLUE_ON.2, 56)
            } else {
                (255, 255, 255, 13)
            };
            let pill_border = if active_pct {
                (BLUE_ON.0, BLUE_ON.1, BLUE_ON.2, 190)
            } else {
                BORDER_SUBTLE
            };
            canvas.fill_round_rect(px, py, pw, ph, ph * 0.5, pill_bg);
            canvas.stroke_round_rect(px, py, pw, ph, ph * 0.5, 1.0, pill_border);
            draw_canvas_text(
                &mut canvas,
                "%",
                px + 11.0 * scale,
                cmid - 7.5 * scale,
                10.5 * scale,
                true,
                if active_pct { BLUE_ON } else { (FG_MUTED.0, FG_MUTED.1, FG_MUTED.2, 150) },
            );

            canvas.draw_pill_switch(pad_x + card_w - 50.0 * scale, cmid, on, true, !parent_on, scale);

            state.settings_hits.push(HitZone {
                x: pad_x,
                y,
                w: card_w - 96.0 * scale,
                h: ch_h,
                action: HitAction::Toggle((*wkey).to_string()),
            });
            state.settings_hits.push(HitZone {
                x: px - 4.0 * scale,
                y: py - 4.0 * scale,
                w: pw + 8.0 * scale,
                h: ph + 8.0 * scale,
                action: HitAction::Toggle((*pct_key).to_string()),
            });
            state.settings_hits.push(HitZone {
                x: pad_x + card_w - 56.0 * scale,
                y,
                w: 56.0 * scale,
                h: ch_h,
                action: HitAction::Toggle((*wkey).to_string()),
            });
            y += ch_h;
        }
    }

    y += 8.0 * scale;

    // Card 2: Placement & preferences
    let prefs = [
        ("System tray", "p_menu"),
        ("Taskbar icon", "p_dock"),
        ("Floating bar", "p_float"),
        ("Low-usage alerts", "notify"),
    ];
    let card2_h = (prefs.len() as f32 + 2.0) * 32.0 * scale;
    draw_card(&mut canvas, y, card2_h);

    for (idx, (label, key)) in prefs.iter().enumerate() {
        if idx > 0 {
            canvas.draw_hline(pad_x + 12.0 * scale, y, card_w - 12.0 * scale, HAIRLINE);
        }
        let rh = 32.0 * scale;
        let mid_y = y + rh * 0.5;
        let on = state.draft.get(key);
        draw_canvas_text(
            &mut canvas,
            label,
            pad_x + 12.0 * scale,
            mid_y - 8.5 * scale,
            12.5 * scale,
            false,
            if on { FG_PRIMARY } else { FG_MUTED },
        );
        canvas.draw_pill_switch(pad_x + card_w - 50.0 * scale, mid_y, on, true, false, scale);
        state.settings_hits.push(HitZone {
            x: pad_x,
            y,
            w: card_w,
            h: rh,
            action: HitAction::Toggle((*key).to_string()),
        });
        y += rh;
    }

    // Open at login
    canvas.draw_hline(pad_x + 12.0 * scale, y, card_w - 12.0 * scale, HAIRLINE);
    {
        let rh = 32.0 * scale;
        let mid_y = y + rh * 0.5;
        let on = state.draft.open_at_login;
        draw_canvas_text(
            &mut canvas,
            "Open at login",
            pad_x + 12.0 * scale,
            mid_y - 8.5 * scale,
            12.5 * scale,
            false,
            if on { FG_PRIMARY } else { FG_MUTED },
        );
        canvas.draw_pill_switch(pad_x + card_w - 50.0 * scale, mid_y, on, true, false, scale);
        state.settings_hits.push(HitZone {
            x: pad_x,
            y,
            w: card_w,
            h: rh,
            action: HitAction::ToggleLogin,
        });
        y += rh;
    }

    // Refresh interval (1m / 3m / 5m)
    canvas.draw_hline(pad_x + 12.0 * scale, y, card_w - 12.0 * scale, HAIRLINE);
    {
        let rh = 32.0 * scale;
        let mid_y = y + rh * 0.5;
        draw_canvas_text(
            &mut canvas,
            "Refresh every",
            pad_x + 12.0 * scale,
            mid_y - 8.5 * scale,
            12.5 * scale,
            false,
            FG_PRIMARY,
        );
        let mut bx = pad_x + card_w - 118.0 * scale;
        for m in [1u32, 3, 5] {
            let bw = 34.0 * scale;
            let bh = 20.0 * scale;
            let by = mid_y - bh * 0.5;
            let active = state.draft.interval == m;
            canvas.fill_round_rect(bx, by, bw, bh, 6.0 * scale, if active { BLUE_ON } else { SWITCH_OFF });
            draw_canvas_text(
                &mut canvas,
                &format!("{m}m"),
                bx + 9.0 * scale,
                mid_y - 7.5 * scale,
                11.0 * scale,
                true,
                if active { (255, 255, 255, 255) } else { FG_MUTED },
            );
            state.settings_hits.push(HitZone {
                x: bx,
                y: by,
                w: bw,
                h: bh,
                action: HitAction::SetInterval(m),
            });
            bx += 37.0 * scale;
        }
        y += rh + 10.0 * scale;
    }

    let measurer = GdiMeasurer::new();

    if has_update {
        let up_h = 30.0 * scale;
        canvas.fill_round_rect(pad_x, y, card_w, up_h, 8.0 * scale, (ACCENT_ORANGE.0, ACCENT_ORANGE.1, ACCENT_ORANGE.2, 51));
        let txt = format!("↑ Update to {}", state.latest_version);
        let tw = measurer.measure_width(&txt, 12.0 * scale, true);
        draw_canvas_text(
            &mut canvas,
            &txt,
            pad_x + (card_w - tw) * 0.5,
            y + 7.0 * scale,
            12.0 * scale,
            true,
            ACCENT_ORANGE,
        );
        state.settings_hits.push(HitZone {
            x: pad_x,
            y,
            w: card_w,
            h: up_h,
            action: HitAction::Update,
        });
        y += 38.0 * scale;
    }

    // Save button
    let save_h = 34.0 * scale;
    let save_col = if state.saved_flash { SAVED_GREEN } else { BLUE_ON };
    canvas.fill_round_rect(pad_x, y, card_w, save_h, 8.0 * scale, save_col);
    let save_txt = if state.saved_flash { "Saved ✓" } else { "Save" };
    let stw = measurer.measure_width(save_txt, 13.0 * scale, true);
    draw_canvas_text(
        &mut canvas,
        save_txt,
        pad_x + (card_w - stw) * 0.5,
        y + 8.0 * scale,
        13.0 * scale,
        true,
        (255, 255, 255, 255),
    );
    state.settings_hits.push(HitZone {
        x: pad_x,
        y,
        w: card_w,
        h: save_h,
        action: HitAction::Save,
    });
    y += save_h + 10.0 * scale;

    // Bottom action links: Details… · Refresh now · Quit
    let action_h = 24.0 * scale;
    let seg_w = card_w / 3.0;
    let actions = [
        ("Details…", HitAction::Details, FG_MUTED),
        ("Refresh now", HitAction::Refresh, FG_MUTED),
        ("Quit", HitAction::Quit, FG_MUTED),
    ];
    for (i, (label, act, col)) in actions.into_iter().enumerate() {
        let sx = pad_x + (i as f32) * seg_w;
        let tw = measurer.measure_width(label, 11.5 * scale, false);
        draw_canvas_text(
            &mut canvas,
            label,
            sx + (seg_w - tw) * 0.5,
            y + 4.0 * scale,
            11.5 * scale,
            false,
            col,
        );
        state.settings_hits.push(HitZone {
            x: sx,
            y,
            w: seg_w,
            h: action_h,
            action: act,
        });
    }

    present_layered(state.hwnd_settings, &canvas, None);
}

fn render_firstrun(state: &mut AppState) {
    state.firstrun_hits.clear();
    let scale = window_scale(state.hwnd_firstrun);
    let w = (400.0 * scale).round() as u32;
    let h = (290.0 * scale).round() as u32;
    let mut canvas = Canvas::new(w, h);
    canvas.fill_round_rect(0.0, 0.0, w as f32, h as f32, 12.0 * scale, BG_SETTINGS_OUTER);
    canvas.stroke_round_rect(0.5, 0.5, w as f32 - 1.0, h as f32 - 1.0, 12.0 * scale, 1.0, BORDER_SUBTLE);

    let pad = 20.0 * scale;
    draw_canvas_text(
        &mut canvas,
        "Where should it live?",
        pad,
        16.0 * scale,
        16.0 * scale,
        true,
        FG_PRIMARY,
    );

    let options: [(&'static str, &str, &str); 3] = [
        ("p_menu", "System tray", "Compact icon near the clock"),
        ("p_dock", "Taskbar icon", "Live taskbar tile, zero screen space"),
        ("p_float", "Floating bar", "Small always-on-top bar"),
    ];
    let mut y = 58.0 * scale;
    for (key, title, desc) in options {
        let cw = w as f32 - pad * 2.0;
        let ch = 64.0 * scale;
        canvas.fill_round_rect(pad, y, cw, ch, 10.0 * scale, BG_SETTINGS_CARD);
        canvas.stroke_round_rect(pad, y, cw, ch, 10.0 * scale, 1.0, BORDER_SUBTLE);

        let icon = render_square_icon_bgra(&state.rows, false, false, (40.0 * scale).round() as u32);
        let ix = (pad + 12.0 * scale).round() as i32;
        let iy = (y + 12.0 * scale).round() as i32;
        for py in 0..icon.height {
            for px in 0..icon.width {
                let idx = ((py * icon.width + px) * 4) as usize;
                let a = icon.pixels[idx + 3];
                if a > 0 {
                    canvas.blend_pixel(
                        ix + px as i32,
                        iy + py as i32,
                        icon.pixels[idx + 2],
                        icon.pixels[idx + 1],
                        icon.pixels[idx],
                        a,
                    );
                }
            }
        }
        draw_canvas_text(&mut canvas, title, pad + 64.0 * scale, y + 14.0 * scale, 13.0 * scale, true, FG_PRIMARY);
        draw_canvas_text(&mut canvas, desc, pad + 64.0 * scale, y + 34.0 * scale, 11.0 * scale, false, FG_MUTED);
        state.firstrun_hits.push(HitZone {
            x: pad,
            y,
            w: cw,
            h: ch,
            action: HitAction::PickFirstRun(key),
        });
        y += ch + 10.0 * scale;
    }

    present_layered(state.hwnd_firstrun, &canvas, None);
}

fn render_tooltip(state: &AppState) {
    let Some(text) = build_tooltip(&state.rows, &state.errors) else {
        unsafe { ShowWindow(state.hwnd_tooltip, SW_HIDE) };
        return;
    };
    let scale = window_scale(state.hwnd_float);
    let font_px = 11.0 * scale;
    let pad = 8.0 * scale;
    let line_h = 16.0 * scale;
    let measurer = GdiMeasurer::new();
    let lines: Vec<&str> = text.lines().collect();
    let max_w = lines
        .iter()
        .map(|l| measurer.measure_width(l, font_px, false))
        .fold(0.0f32, f32::max);
    let w = (max_w + pad * 2.0).ceil() as u32;
    let h = (lines.len() as f32 * line_h + pad * 2.0).ceil() as u32;

    let mut canvas = Canvas::new(w, h);
    canvas.fill_round_rect(0.0, 0.0, w as f32, h as f32, 8.0 * scale, BG_SETTINGS_CARD);
    canvas.stroke_round_rect(0.5, 0.5, w as f32 - 1.0, h as f32 - 1.0, 8.0 * scale, 1.0, BORDER_SUBTLE);
    for (i, line) in lines.iter().enumerate() {
        draw_canvas_text(
            &mut canvas,
            line,
            pad,
            pad + i as f32 * line_h,
            font_px,
            false,
            FG_PRIMARY,
        );
    }

    let mut frc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe { GetWindowRect(state.hwnd_float, &mut frc) };
    let work = monitor_work_area(state.hwnd_float);
    let mut tx = frc.left;
    let mut ty = frc.bottom + (6.0 * scale) as i32;
    if ty + h as i32 > work.bottom {
        ty = frc.top - h as i32 - (6.0 * scale) as i32;
    }
    tx = tx.clamp(work.left + 4, (work.right - w as i32 - 4).max(work.left + 4));

    present_layered(state.hwnd_tooltip, &canvas, Some((tx, ty)));
    unsafe { ShowWindow(state.hwnd_tooltip, SW_SHOWNOACTIVATE) };
}

fn update_tray_icon(state: &mut AppState) {
    let p = Presence::load(&state.store);
    if !p.menubar {
        if state.tray_added {
            let mut nid: NOTIFYICONDATAW = unsafe { core::mem::zeroed() };
            nid.cbSize = core::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = state.hwnd_ctrl;
            nid.uID = TRAY_ICON_ID;
            unsafe { Shell_NotifyIconW(NIM_DELETE, &nid) };
            state.tray_added = false;
        }
        return;
    }

    let icon_sz = (unsafe { GetSystemMetrics(SM_CXSMICON) }).clamp(16, 64) as u32;
    let canvas = render_square_icon_bgra(&state.rows, !state.errors.is_empty(), state.update_available, icon_sz);
    let new_icon = create_hicon_from_canvas(&canvas);
    let old_icon = state.tray_hicon;
    state.tray_hicon = new_icon;

    let mut nid: NOTIFYICONDATAW = unsafe { core::mem::zeroed() };
    nid.cbSize = core::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = state.hwnd_ctrl;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
    nid.uCallbackMessage = WM_AIB_TRAY;
    nid.hIcon = state.tray_hicon;
    let tip = build_tooltip(&state.rows, &state.errors).unwrap_or_else(|| "AI Usage Barometer".into());
    copy_wide_trunc(&mut nid.szTip, &tip);

    if !state.tray_added {
        unsafe {
            Shell_NotifyIconW(NIM_ADD, &nid);
            nid.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &nid);
        }
        state.tray_added = true;
    } else {
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
    }

    if !old_icon.is_null() {
        unsafe { DestroyIcon(old_icon) };
    }
}

fn post_balloon(state: &AppState, title: &str, body: &str) {
    if !state.tray_added {
        return;
    }
    let mut nid: NOTIFYICONDATAW = unsafe { core::mem::zeroed() };
    nid.cbSize = core::mem::size_of::<NOTIFYICONDATAW>() as u32;
    nid.hWnd = state.hwnd_ctrl;
    nid.uID = TRAY_ICON_ID;
    nid.uFlags = NIF_INFO;
    nid.dwInfoFlags = NIIF_WARNING;
    copy_wide_trunc(&mut nid.szInfoTitle, title);
    copy_wide_trunc(&mut nid.szInfo, body);
    unsafe { Shell_NotifyIconW(NIM_MODIFY, &nid) };
}

fn update_taskbar_icon(state: &mut AppState) {
    let p = Presence::load(&state.store);
    if !p.dock {
        unsafe { ShowWindow(state.hwnd_taskbar, SW_HIDE) };
        return;
    }
    let big_canvas = render_square_icon_bgra(&state.rows, !state.errors.is_empty(), state.update_available, 128);
    let small_canvas = render_square_icon_bgra(&state.rows, !state.errors.is_empty(), state.update_available, 32);
    let new_big = create_hicon_from_canvas(&big_canvas);
    let new_small = create_hicon_from_canvas(&small_canvas);

    let old_big = state.taskbar_icon_big;
    let old_small = state.taskbar_icon_small;
    state.taskbar_icon_big = new_big;
    state.taskbar_icon_small = new_small;

    unsafe {
        SendMessageW(state.hwnd_taskbar, WM_SETICON, ICON_BIG as usize, new_big as isize);
        SendMessageW(state.hwnd_taskbar, WM_SETICON, ICON_SMALL as usize, new_small as isize);
        ShowWindow(state.hwnd_taskbar, SW_SHOWNOACTIVATE);
        if !old_big.is_null() {
            DestroyIcon(old_big);
        }
        if !old_small.is_null() {
            DestroyIcon(old_small);
        }
    }
}

fn apply_presence(state: &mut AppState) {
    let p = Presence::load(&state.store);
    if p.float && !fullscreen_active() {
        render_float(state);
        unsafe { ShowWindow(state.hwnd_float, SW_SHOWNOACTIVATE) };
    } else {
        unsafe {
            ShowWindow(state.hwnd_float, SW_HIDE);
            ShowWindow(state.hwnd_tooltip, SW_HIDE);
        }
    }
    update_tray_icon(state);
    update_taskbar_icon(state);
}

fn restart_timer(state: &AppState) {
    let iv_ms = state.store.interval_minutes() * 60 * 1000;
    unsafe {
        KillTimer(state.hwnd_ctrl, TIMER_REFRESH);
        SetTimer(state.hwnd_ctrl, TIMER_REFRESH, iv_ms, None);
    }
}

fn trigger_refresh(state: &mut AppState, force: bool) {
    if state.is_refreshing {
        if force {
            state.pending_force = true;
        }
        return;
    }
    state.is_refreshing = true;
    state.pending_force = false;

    let (tx, rx) = mpsc::channel();
    state.usage_rx = Some(rx);
    let dir = state.store.dir().to_path_buf();
    let hwnd_val = state.hwnd_ctrl as isize;
    thread::spawn(move || {
        let store = SettingsStore::new(dir);
        let client = default_client();
        let usage = providers::fetch_all(&store, client.as_ref(), force, true);
        let _ = tx.send(usage);
        unsafe {
            PostMessageW(hwnd_val as HWND, WM_AIB_USAGE_READY, 0, 0);
        }
    });
}

fn trigger_update(state: &mut AppState) {
    if crate::providers::updater::is_msix_packaged() || state.is_updating {
        return;
    }
    state.is_updating = true;
    let dir = state.store.dir().to_path_buf();
    let (tx, rx) = mpsc::channel();
    state.update_rx = Some(rx);
    let hwnd_val = state.hwnd_ctrl as isize;
    thread::spawn(move || {
        let store = SettingsStore::new(dir);
        let client = default_client();
        let res = download_and_verify_installer(&store, client.as_ref()).and_then(|(tag, path)| {
            launch_installer_detached(&path)?;
            Ok(tag)
        });
        let _ = tx.send(res);
        unsafe {
            PostMessageW(hwnd_val as HWND, WM_AIB_UPDATE_DONE, 0, 0);
        }
    });
}

fn notify_if_low(state: &mut AppState) {
    if !state.store.read_bool("notify", true) {
        return;
    }
    let alerts: Vec<(String, String)> = state
        .rows
        .iter()
        .filter_map(|r| {
            let key = format!("{}/{}", r.service, r.label);
            if r.left >= 0 && r.left <= 10 {
                if state.warned.insert(key) {
                    let body = if r.resets.is_empty() {
                        String::new()
                    } else {
                        format!("recovers in {}", r.resets)
                    };
                    return Some((format!("{} {} — {}% left", r.service, r.label, r.left), body));
                }
            } else if r.left >= 20 {
                state.warned.remove(&key);
            }
            None
        })
        .collect();
    for (title, body) in alerts {
        post_balloon(state, &title, &body);
    }
}

fn apply_usage(state: &mut AppState, usage: Usage) {
    state.update_available = usage.update.available;
    state.latest_version = usage.update.latest.clone();
    let should_auto_update = usage.update.available
        && !usage.update.latest.is_empty()
        && semver_is_newer(&usage.update.latest, &usage.version)
        && !state.is_updating
        && state.attempted_update_version != usage.update.latest;
    if should_auto_update {
        state.attempted_update_version = usage.update.latest.clone();
        post_balloon(
            state,
            &format!("AI Usage Barometer {}", usage.update.latest),
            "Updating automatically in the background…",
        );
        trigger_update(state);
    }

    let (rows, errors) = build_rows_and_errors(&usage, &state.store);
    state.last_usage = Some(usage);
    state.rows = rows;
    state.errors = errors;

    apply_presence(state);
    if unsafe { IsWindowVisible(state.hwnd_detail) } != 0 {
        render_detail(state);
    }
    clamp_float_window(state);
    notify_if_low(state);

    if !state.firstrun_shown && state.store.first_run_needed() && !state.rows.is_empty() {
        state.firstrun_shown = true;
        render_firstrun(state);
        center_window(state.hwnd_firstrun);
        unsafe {
            ShowWindow(state.hwnd_firstrun, SW_SHOW);
            SetForegroundWindow(state.hwnd_firstrun);
        }
    }
}

fn center_window(hwnd: HWND) {
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe { GetWindowRect(hwnd, &mut rc) };
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let work = monitor_work_area(hwnd);
    let x = work.left + ((work.right - work.left) - w) / 2;
    let y = work.top + ((work.bottom - work.top) - h) / 2;
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE);
    }
}

fn show_detail_popup(state: &mut AppState) {
    render_detail(state);
    if unsafe { IsWindowVisible(state.hwnd_detail) } == 0 {
        center_window(state.hwnd_detail);
    }
    unsafe {
        ShowWindow(state.hwnd_detail, SW_SHOW);
        SetForegroundWindow(state.hwnd_detail);
    }
}

fn show_settings_popup(state: &mut AppState) {
    state.draft = DraftSettings::from_store(&state.store, is_open_at_login());
    state.saved_flash = false;
    render_settings(state);

    let mut pt = POINT { x: 0, y: 0 };
    unsafe { GetCursorPos(&mut pt) };
    let mut rc = RECT {
        left: 0,
        top: 0,
        right: 0,
        bottom: 0,
    };
    unsafe { GetWindowRect(state.hwnd_settings, &mut rc) };
    let w = rc.right - rc.left;
    let h = rc.bottom - rc.top;
    let hmon = unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST) };
    let mut mi: MONITORINFO = unsafe { core::mem::zeroed() };
    mi.cbSize = core::mem::size_of::<MONITORINFO>() as u32;
    let work = if unsafe { GetMonitorInfoW(hmon, &mut mi) } != 0 {
        mi.rcWork
    } else {
        monitor_work_area(state.hwnd_settings)
    };
    let x = (pt.x - w / 2).clamp(work.left + 8, (work.right - w - 8).max(work.left + 8));
    let y = (pt.y - h - 8)
        .max(work.top + 8)
        .min((work.bottom - h - 8).max(work.top + 8));
    unsafe {
        SetWindowPos(state.hwnd_settings, HWND_TOPMOST, x, y, 0, 0, SWP_NOSIZE);
        ShowWindow(state.hwnd_settings, SW_SHOW);
        SetForegroundWindow(state.hwnd_settings);
    }
}

fn hit_test(zones: &[HitZone], x: i32, y: i32) -> Option<HitAction> {
    let fx = x as f32;
    let fy = y as f32;
    for z in zones.iter().rev() {
        if fx >= z.x && fx <= z.x + z.w && fy >= z.y && fy <= z.y + z.h {
            return Some(z.action.clone());
        }
    }
    None
}

fn handle_hit_action(state: &mut AppState, action: HitAction) {
    match action {
        HitAction::Toggle(key) => {
            state.draft.toggle_key(&key);
            state.saved_flash = false;
            render_settings(state);
        }
        HitAction::SetInterval(m) => {
            state.draft.interval = m;
            state.saved_flash = false;
            render_settings(state);
        }
        HitAction::ToggleLogin => {
            state.draft.open_at_login = !state.draft.open_at_login;
            state.saved_flash = false;
            render_settings(state);
        }
        HitAction::Save => {
            state.draft.commit(&state.store);
            set_open_at_login(state.draft.open_at_login);
            state.saved_flash = true;
            render_settings(state);
            apply_presence(state);
            restart_timer(state);
            if let Some(last) = state.last_usage.clone() {
                apply_usage(state, last);
            }
            trigger_refresh(state, true);
            unsafe { SetTimer(state.hwnd_ctrl, TIMER_SAVED_CLOSE, 160, None) };
        }
        HitAction::Update => {
            unsafe { ShowWindow(state.hwnd_settings, SW_HIDE) };
            trigger_update(state);
        }
        HitAction::Details => {
            unsafe { ShowWindow(state.hwnd_settings, SW_HIDE) };
            show_detail_popup(state);
        }
        HitAction::Refresh => {
            unsafe { ShowWindow(state.hwnd_settings, SW_HIDE) };
            trigger_refresh(state, true);
        }
        HitAction::Quit => {
            unsafe { PostMessageW(state.hwnd_ctrl, WM_AIB_QUIT, 0, 0) };
        }
        HitAction::CloseDetail => {
            unsafe { ShowWindow(state.hwnd_detail, SW_HIDE) };
        }
        HitAction::PickFirstRun(chosen) => {
            for k in ["p_menu", "p_dock", "p_float"] {
                state.store.write(k, if k == chosen { "1" } else { "0" });
            }
            unsafe { ShowWindow(state.hwnd_firstrun, SW_HIDE) };
            apply_presence(state);
            trigger_refresh(state, false);
        }
    }
}

fn with_state<R>(f: impl FnOnce(&mut AppState) -> R) -> Option<R> {
    STATE.with(|cell| {
        let mut guard = cell.borrow_mut();
        guard.as_mut().map(|s| f(s))
    })
}

fn low_high_i16(lparam: LPARAM) -> (i32, i32) {
    let x = (lparam & 0xFFFF) as i16 as i32;
    let y = ((lparam >> 16) & 0xFFFF) as i16 as i32;
    (x, y)
}

unsafe extern "system" fn ctrl_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_AIB_TRAY => {
            let ev = (lparam & 0xFFFF) as u32;
            match ev {
                WM_LBUTTONUP | NIN_SELECT | NIN_KEYSELECT => {
                    with_state(show_detail_popup);
                }
                WM_RBUTTONUP | WM_CONTEXTMENU => {
                    with_state(show_settings_popup);
                }
                _ => {}
            }
            0
        }
        WM_AIB_USAGE_READY => {
            with_state(|s| {
                s.is_refreshing = false;
                if let Some(rx) = s.usage_rx.take() {
                    while let Ok(u) = rx.try_recv() {
                        apply_usage(s, u);
                    }
                }
                if s.pending_force {
                    s.pending_force = false;
                    trigger_refresh(s, true);
                }
            });
            0
        }
        WM_AIB_UPDATE_DONE => {
            with_state(|s| {
                s.is_updating = false;
                if let Some(rx) = s.update_rx.take() {
                    while let Ok(res) = rx.try_recv() {
                        if let Ok(tag) = res {
                            post_balloon(s, &format!("AI Usage Barometer {tag}"), "Installing update…");
                        }
                    }
                }
            });
            0
        }
        WM_AIB_SHOW_DETAIL => {
            with_state(show_detail_popup);
            0
        }
        WM_TIMER => {
            match wparam {
                TIMER_REFRESH => {
                    with_state(|s| trigger_refresh(s, false));
                }
                TIMER_FULLSCREEN => {
                    with_state(|s| {
                        let wanted = Presence::load(&s.store).float && !fullscreen_active();
                        let vis = IsWindowVisible(s.hwnd_float) != 0;
                        if wanted && !vis {
                            render_float(s);
                            ShowWindow(s.hwnd_float, SW_SHOWNOACTIVATE);
                        } else if !wanted && vis {
                            ShowWindow(s.hwnd_float, SW_HIDE);
                            ShowWindow(s.hwnd_tooltip, SW_HIDE);
                        }
                    });
                }
                TIMER_SNAP => {
                    KillTimer(hwnd, TIMER_SNAP);
                    with_state(snap_float_to_edges);
                }
                TIMER_SAVED_CLOSE => {
                    KillTimer(hwnd, TIMER_SAVED_CLOSE);
                    with_state(|s| ShowWindow(s.hwnd_settings, SW_HIDE));
                }
                _ => {}
            }
            0
        }
        WM_POWERBROADCAST => {
            if wparam as u32 == PBT_APMRESUMEAUTOMATIC || wparam as u32 == PBT_APMRESUMESUSPEND {
                with_state(|s| trigger_refresh(s, false));
            }
            1
        }
        WM_DISPLAYCHANGE => {
            with_state(|s| {
                clamp_float_window(s);
                apply_presence(s);
            });
            0
        }
        WM_AIB_QUIT | WM_CLOSE => {
            with_state(|s| {
                if s.tray_added {
                    let mut nid: NOTIFYICONDATAW = core::mem::zeroed();
                    nid.cbSize = core::mem::size_of::<NOTIFYICONDATAW>() as u32;
                    nid.hWnd = s.hwnd_ctrl;
                    nid.uID = TRAY_ICON_ID;
                    Shell_NotifyIconW(NIM_DELETE, &nid);
                    s.tray_added = false;
                }
            });
            DestroyWindow(hwnd);
            PostQuitMessage(0);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn float_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            SetCapture(hwnd);
            let mut pt = POINT { x: 0, y: 0 };
            GetCursorPos(&mut pt);
            let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
            GetWindowRect(hwnd, &mut rc);
            with_state(|s| {
                s.float_dragging = true;
                s.float_moved = false;
                s.float_drag_cursor = pt;
                s.float_drag_origin = POINT { x: rc.left, y: rc.top };
                ShowWindow(s.hwnd_tooltip, SW_HIDE);
            });
            0
        }
        WM_MOUSEMOVE => {
            let mut handled = false;
            with_state(|s| {
                if s.float_dragging {
                    handled = true;
                    let mut pt = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut pt);
                    let dx = pt.x - s.float_drag_cursor.x;
                    let dy = pt.y - s.float_drag_cursor.y;
                    if dx.abs() >= 4 || dy.abs() >= 4 {
                        s.float_moved = true;
                    }
                    if s.float_moved {
                        let nx = s.float_drag_origin.x + dx;
                        let ny = s.float_drag_origin.y + dy;
                        SetWindowPos(hwnd, HWND_TOPMOST, nx, ny, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);
                        s.store.write("float_x", &nx.to_string());
                        s.store.write("float_y", &ny.to_string());
                    }
                } else if !s.float_hovering {
                    s.float_hovering = true;
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: core::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_HOVER | TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 350,
                    };
                    TrackMouseEvent(&mut tme);
                }
            });
            if handled { 0 } else { DefWindowProcW(hwnd, msg, wparam, lparam) }
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            with_state(|s| {
                let was_drag = s.float_moved;
                s.float_dragging = false;
                s.float_moved = false;
                if was_drag {
                    SetTimer(s.hwnd_ctrl, TIMER_SNAP, 250, None);
                } else {
                    show_detail_popup(s);
                }
            });
            0
        }
        WM_MOUSEHOVER => {
            with_state(|s| {
                if !s.float_dragging {
                    render_tooltip(s);
                }
            });
            0
        }
        WM_MOUSELEAVE => {
            with_state(|s| {
                s.float_hovering = false;
                ShowWindow(s.hwnd_tooltip, SW_HIDE);
            });
            0
        }
        WM_RBUTTONUP | WM_CONTEXTMENU => {
            with_state(|s| {
                ShowWindow(s.hwnd_tooltip, SW_HIDE);
                show_settings_popup(s);
            });
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn detail_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let (x, y) = low_high_i16(lparam);
            let hit = with_state(|s| hit_test(&s.detail_hits, x, y)).flatten();
            if let Some(action) = hit {
                with_state(|s| handle_hit_action(s, action));
            } else {
                SetCapture(hwnd);
                let mut pt = POINT { x: 0, y: 0 };
                GetCursorPos(&mut pt);
                let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
                GetWindowRect(hwnd, &mut rc);
                with_state(|s| {
                    s.detail_dragging = true;
                    s.detail_drag_cursor = pt;
                    s.detail_drag_origin = POINT { x: rc.left, y: rc.top };
                });
            }
            0
        }
        WM_MOUSEMOVE => {
            with_state(|s| {
                if s.detail_dragging {
                    let mut pt = POINT { x: 0, y: 0 };
                    GetCursorPos(&mut pt);
                    let nx = s.detail_drag_origin.x + (pt.x - s.detail_drag_cursor.x);
                    let ny = s.detail_drag_origin.y + (pt.y - s.detail_drag_cursor.y);
                    SetWindowPos(hwnd, HWND_TOPMOST, nx, ny, 0, 0, SWP_NOSIZE);
                }
            });
            0
        }
        WM_LBUTTONUP => {
            ReleaseCapture();
            with_state(|s| s.detail_dragging = false);
            0
        }
        WM_RBUTTONUP | WM_CONTEXTMENU => {
            with_state(show_settings_popup);
            0
        }
        WM_KEYDOWN if wparam as i32 == VK_ESCAPE as i32 => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn settings_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let (x, y) = low_high_i16(lparam);
            let hit = with_state(|s| hit_test(&s.settings_hits, x, y)).flatten();
            if let Some(action) = hit {
                with_state(|s| handle_hit_action(s, action));
            }
            0
        }
        WM_KEYDOWN if wparam as i32 == VK_ESCAPE as i32 => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_ACTIVATE if (wparam & 0xFFFF) as u32 == WA_INACTIVE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn firstrun_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_LBUTTONDOWN => {
            let (x, y) = low_high_i16(lparam);
            let hit = with_state(|s| hit_test(&s.firstrun_hits, x, y)).flatten();
            if let Some(action) = hit {
                with_state(|s| handle_hit_action(s, action));
            }
            0
        }
        WM_CLOSE => {
            ShowWindow(hwnd, SW_HIDE);
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn taskbar_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_ACTIVATE if (wparam & 0xFFFF) as u32 != WA_INACTIVE => {
            with_state(show_detail_popup);
            0
        }
        WM_SYSCOMMAND if (wparam & 0xFFF0) as u32 == SC_RESTORE => {
            with_state(show_detail_popup);
            0
        }
        WM_CLOSE => {
            with_state(|s| PostMessageW(s.hwnd_ctrl, WM_AIB_QUIT, 0, 0));
            0
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe extern "system" fn tooltip_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    DefWindowProcW(hwnd, msg, wparam, lparam)
}

unsafe fn register_class(hinstance: HINSTANCE, name: &str, proc_fn: WNDPROC) {
    let class_w = to_wide(name);
    let mut wc: WNDCLASSW = core::mem::zeroed();
    wc.lpfnWndProc = proc_fn;
    wc.hInstance = hinstance;
    wc.lpszClassName = class_w.as_ptr();
    wc.hCursor = LoadCursorW(ptr::null_mut(), IDC_ARROW);
    RegisterClassW(&wc);
}

pub fn quit_existing_instance() -> i32 {
    let class_w = to_wide(CLASS_CONTROLLER);
    let hwnd = unsafe { FindWindowW(class_w.as_ptr(), ptr::null()) };
    if !hwnd.is_null() {
        unsafe { PostMessageW(hwnd, WM_AIB_QUIT, 0, 0) };
        for _ in 0..30 {
            thread::sleep(std::time::Duration::from_millis(100));
            if unsafe { FindWindowW(class_w.as_ptr(), ptr::null()) }.is_null() {
                break;
            }
        }
    }
    0
}

pub fn run_gui() -> i32 {
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);

        let mutex_name = to_wide(MUTEX_NAME);
        let _mutex = CreateMutexW(ptr::null(), 1, mutex_name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let class_w = to_wide(CLASS_CONTROLLER);
            let existing = FindWindowW(class_w.as_ptr(), ptr::null());
            if !existing.is_null() {
                PostMessageW(existing, WM_AIB_SHOW_DETAIL, 0, 0);
            }
            return 0;
        }

        let hinstance = GetModuleHandleW(ptr::null());
        register_class(hinstance, CLASS_CONTROLLER, Some(ctrl_proc));
        register_class(hinstance, CLASS_FLOAT, Some(float_proc));
        register_class(hinstance, CLASS_DETAIL, Some(detail_proc));
        register_class(hinstance, CLASS_SETTINGS, Some(settings_proc));
        register_class(hinstance, CLASS_FIRSTRUN, Some(firstrun_proc));
        register_class(hinstance, CLASS_TASKBAR, Some(taskbar_proc));
        register_class(hinstance, CLASS_TOOLTIP, Some(tooltip_proc));

        let title = to_wide("AI Usage Barometer");
        let hwnd_ctrl = CreateWindowExW(
            0,
            to_wide(CLASS_CONTROLLER).as_ptr(),
            title.as_ptr(),
            WS_OVERLAPPED,
            0,
            0,
            0,
            0,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );
        let hwnd_float = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            to_wide(CLASS_FLOAT).as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            100,
            100,
            240,
            40,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );
        let hwnd_detail = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            to_wide(CLASS_DETAIL).as_ptr(),
            to_wide("AI Usage").as_ptr(),
            WS_POPUP,
            100,
            100,
            300,
            180,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );
        let hwnd_settings = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
            to_wide(CLASS_SETTINGS).as_ptr(),
            to_wide("Display settings").as_ptr(),
            WS_POPUP,
            100,
            100,
            328,
            628,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );
        let hwnd_firstrun = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST,
            to_wide(CLASS_FIRSTRUN).as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            100,
            100,
            400,
            290,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );
        let hwnd_taskbar = CreateWindowExW(
            WS_EX_APPWINDOW,
            to_wide(CLASS_TASKBAR).as_ptr(),
            title.as_ptr(),
            WS_POPUP | WS_SYSMENU | WS_MINIMIZEBOX,
            -32000,
            -32000,
            1,
            1,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );
        let hwnd_tooltip = CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            to_wide(CLASS_TOOLTIP).as_ptr(),
            ptr::null(),
            WS_POPUP,
            0,
            0,
            100,
            32,
            ptr::null_mut(),
            ptr::null_mut(),
            hinstance,
            ptr::null(),
        );

        let store = SettingsStore::default_store();
        let draft = DraftSettings::from_store(&store, is_open_at_login());

        // Restore saved floating bar coordinates or anchor top-right of primary work area
        let work = monitor_work_area(hwnd_float);
        let fx = store
            .read("float_x", "")
            .parse::<i32>()
            .unwrap_or(work.right - 344);
        let fy = store
            .read("float_y", "")
            .parse::<i32>()
            .unwrap_or(work.top + 24);
        SetWindowPos(hwnd_float, HWND_TOPMOST, fx, fy, 0, 0, SWP_NOSIZE | SWP_NOACTIVATE);

        let state = Box::new(AppState {
            hinstance,
            store,
            hwnd_ctrl,
            hwnd_float,
            hwnd_detail,
            hwnd_settings,
            hwnd_firstrun,
            hwnd_taskbar,
            hwnd_tooltip,
            tray_added: false,
            tray_hicon: ptr::null_mut(),
            taskbar_icon_big: ptr::null_mut(),
            taskbar_icon_small: ptr::null_mut(),
            last_usage: None,
            rows: vec![],
            errors: vec!["Loading usage…".into()],
            update_available: false,
            latest_version: String::new(),
            is_refreshing: false,
            pending_force: false,
            is_updating: false,
            attempted_update_version: String::new(),
            warned: HashSet::new(),
            usage_rx: None,
            update_rx: None,
            draft,
            saved_flash: false,
            settings_hits: vec![],
            detail_hits: vec![],
            firstrun_hits: vec![],
            firstrun_shown: false,
            float_dragging: false,
            float_moved: false,
            float_drag_cursor: POINT { x: 0, y: 0 },
            float_drag_origin: POINT { x: 0, y: 0 },
            float_hovering: false,
            detail_dragging: false,
            detail_drag_cursor: POINT { x: 0, y: 0 },
            detail_drag_origin: POINT { x: 0, y: 0 },
        });

        STATE.with(|cell| {
            *cell.borrow_mut() = Some(state);
        });

        with_state(|s| {
            let _ = s.hinstance;
            let _ = APP_VERSION;
            apply_presence(s);
            clamp_float_window(s);
            restart_timer(s);
            SetTimer(s.hwnd_ctrl, TIMER_FULLSCREEN, 1500, None);
            trigger_refresh(s, false);
        });

        let mut msg: MSG = core::mem::zeroed();
        while GetMessageW(&mut msg, ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    0
}
