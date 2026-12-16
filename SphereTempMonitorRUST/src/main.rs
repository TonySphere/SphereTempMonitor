#![windows_subsystem = "windows"]

use image::{imageops::FilterType, GenericImageView};
use nvml_wrapper::enum_wrappers::device::TemperatureSensor;
use nvml_wrapper::Nvml;
use serde::{Deserialize, Serialize};
use std::env;
use std::ffi::c_void;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicI32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, Instant};
use windows::core::PCWSTR;
use windows::Win32::Foundation::{COLORREF, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWINDOWATTRIBUTE};
use windows::Win32::Graphics::Gdi::{
    AlphaBlend, BeginPaint, BitBlt, ClientToScreen, CreateBitmap, CreateCompatibleBitmap,
    CreateCompatibleDC, CreateFontW, CreatePen, CreateSolidBrush, DeleteDC, DeleteObject,
    DrawTextW, EndPaint, FillRect, GetDC, GetStockObject, InvalidateRect, LineTo, MoveToEx,
    ReleaseDC, RoundRect, ScreenToClient, SelectObject, SetBkMode, SetDIBits, SetTextColor,
    StretchBlt, UpdateWindow, AC_SRC_ALPHA, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, BLENDFUNCTION,
    CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS,
    DT_CENTER, DT_LEFT, DT_NOCLIP, DT_SINGLELINE, DT_VCENTER, FF_DONTCARE, FW_BOLD, FW_NORMAL,
    HBITMAP, HBRUSH, HDC, NULL_BRUSH, OUT_DEFAULT_PRECIS, PAINTSTRUCT, PS_SOLID, SRCCOPY,
    TRANSPARENT,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::UI::Controls::{DRAWITEMSTRUCT, ODS_SELECTED};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT, VK_BACK, VK_DELETE, VK_DOWN, VK_ESCAPE,
    VK_RETURN, VK_UP,
};
use windows::Win32::UI::Shell::{
    ShellExecuteW, Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
    NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, CreatePopupMenu, CreateWindowExW, DefWindowProcW, DestroyMenu, DestroyWindow,
    DispatchMessageW, GetClientRect, GetCursorPos, GetDlgItem, GetMessageW, GetSystemMetrics,
    GetWindowLongPtrW, GetWindowRect, KillTimer, LoadCursorW, LoadIconW, LoadImageW, MessageBoxW,
    PostMessageW, PostQuitMessage, RegisterClassW, SendMessageW, SetCursor, SetForegroundWindow,
    SetLayeredWindowAttributes, SetTimer, SetWindowLongPtrW, SetWindowPos, ShowWindow,
    TrackPopupMenu, TranslateMessage, BN_CLICKED, BS_OWNERDRAW, CS_HREDRAW, CS_VREDRAW,
    GWLP_USERDATA, HICON, HMENU, HWND_TOPMOST, IDC_HAND, IDI_APPLICATION, IMAGE_ICON,
    LR_DEFAULTSIZE, LR_LOADFROMFILE, LWA_COLORKEY, MB_ICONQUESTION, MB_YESNO, MF_STRING, MSG,
    SM_CXSCREEN, SM_CYSCREEN, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SW_HIDE,
    SW_SHOW, SW_SHOWNOACTIVATE, SW_SHOWNORMAL, TPM_BOTTOMALIGN, TPM_LEFTALIGN, WM_ACTIVATE,
    WM_APP, WM_CHAR, WM_CLOSE, WM_COMMAND, WM_CREATE, WM_DESTROY, WM_DRAWITEM, WM_KEYDOWN,
    WM_LBUTTONDOWN, WM_MOUSEMOVE, WM_PAINT, WM_RBUTTONUP, WM_SETFONT, WM_SETICON, WM_TIMER,
    WNDCLASSW, WINDOW_STYLE, WS_CAPTION, WS_CHILD, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_MINIMIZEBOX, WS_OVERLAPPED, WS_POPUP,
    WS_SYSMENU, WS_TABSTOP, WS_VISIBLE,
};

const EMBEDDED_PAWNIO_SETUP: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/pawnio_setup.bin"));
const EMBEDDED_LOGO_PNG: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/logo.png.bin"));
const EMBEDDED_BG_DARK_PNG: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/fondo_negro_morado.png.bin"));
const EMBEDDED_BG_LIGHT_PNG: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/fondo_blanco_morado.png.bin"));
const EMBEDDED_ICON_ICO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/icono.ico.bin"));
const EMBEDDED_PRESENTMON: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/presentmon.exe.bin"));
const EMBEDDED_CPU_READER: &[u8] =
    include_bytes!(concat!(env!("OUT_DIR"), "/cpu_temp_reader.exe.bin"));

const WM_MOUSELEAVE: u32 = 0x02A3;
const WM_ERASEBKGND: u32 = 0x0014;
const TRANSPARENT_COLOR_KEY: u32 = 0x00010101;
const TIMER_TICK_ID: usize = 1;
const TIMER_TOPMOST_ID: usize = 2;
const CREATE_NO_WINDOW: u32 = 0x08000000;
const CREATE_NEW_CONSOLE: u32 = 0x00000010;
const SWP_HIDEWINDOW: windows::Win32::UI::WindowsAndMessaging::SET_WINDOW_POS_FLAGS =
    windows::Win32::UI::WindowsAndMessaging::SET_WINDOW_POS_FLAGS(0x0080);

const ICON_SMALL_ID: WPARAM = WPARAM(0);
const ICON_BIG_ID: WPARAM = WPARAM(1);

const WM_TRAY_ICON: u32 = WM_APP + 1;
const TRAY_ICON_ID: u32 = 1001;
const CMD_OPEN_SETTINGS: usize = 2001;
const CMD_TOGGLE_OVERLAY: usize = 2002;
const CMD_EXIT_APP: usize = 2003;

const CMD_THEME_DARK: usize = 5001;
const CMD_THEME_LIGHT: usize = 5002;

const CMD_POS_TL: usize = 5101;
const CMD_POS_TR: usize = 5102;
const CMD_POS_BL: usize = 5103;
const CMD_POS_BR: usize = 5104;

const ID_BTN_MINIMIZE: i32 = 3012;
const ID_BTN_RESET: i32 = 3013;

const ID_DLG_MIN: i32 = 4001;
const ID_DLG_EXIT: i32 = 4002;
const ID_DLG_CANCEL: i32 = 4003;

const ID_RST_YES: i32 = 4101;
const ID_RST_NO: i32 = 4102;
const ID_RST_OK: i32 = 4103;

const BGR_NORMAL: u32 = 0x00F2EEEB;
const BGR_WARM: u32 = 0x000098FF;
const BGR_HOT: u32 = 0x00303BFF;

const PAWNIO_DOWNLOAD_URL: &str = "https://github.com/namazso/PawnIO.Releases/releases";
const REG_KEY_PATH: &str = "HKCU\\Software\\SphereTempMonitor";

const THEMES_LIST: [&str; 2] = ["Oscuro", "Claro"];
const CORNERS: [&str; 4] = [
    "Arriba-Izquierda",
    "Arriba-Derecha",
    "Abajo-Izquierda",
    "Abajo-Derecha",
];

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveField {
    None,
    Font,
    MarginX,
    MarginTop,
    MarginBot,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PopupKind {
    Theme,
    Corner,
}

static OVERLAY_VISIBLE: AtomicBool = AtomicBool::new(true);
static SHUTTING_DOWN: AtomicBool = AtomicBool::new(false);
static NVML_GPU_ACTIVE: AtomicBool = AtomicBool::new(false);
static APPLYING_UI: AtomicBool = AtomicBool::new(false);
static BTN_MIN_HOVER: AtomicBool = AtomicBool::new(false);
static BTN_RST_HOVER: AtomicBool = AtomicBool::new(false);
static ACTIVE_FIELD_CODE: AtomicI32 = AtomicI32::new(0);
static LAST_HOVER_KEY: AtomicI32 = AtomicI32::new(0);
static POPUP_HOVER_IDX: AtomicI32 = AtomicI32::new(-1);

fn set_active_field(f: ActiveField) {
    let code = match f {
        ActiveField::None => 0,
        ActiveField::Font => 1,
        ActiveField::MarginX => 2,
        ActiveField::MarginTop => 3,
        ActiveField::MarginBot => 4,
    };
    ACTIVE_FIELD_CODE.store(code, Ordering::Relaxed);
}

fn get_active_field() -> ActiveField {
    match ACTIVE_FIELD_CODE.load(Ordering::Relaxed) {
        1 => ActiveField::Font,
        2 => ActiveField::MarginX,
        3 => ActiveField::MarginTop,
        4 => ActiveField::MarginBot,
        _ => ActiveField::None,
    }
}

struct ThemePalette {
    is_dark: bool,
    bg: u32,
    caption_bg: u32,
    card_border: u32,
    fg: u32,
    title_fg: u32,
    accent: u32,
    accent_hover: u32,
    wine: u32,
    wine_hover: u32,
    entry_bg: u32,
    entry_border: u32,
    entry_focus_border: u32,
    spin_divider: u32,
    spin_hover_bg: u32,
    spin_arrow: u32,
    chk_bg: u32,
    chk_border: u32,
    chk_border_checked: u32,
    btn_sec_bg: u32,
    btn_sec_hover: u32,
}

fn rgb(r: u8, g: u8, b: u8) -> u32 {
    (r as u32) | ((g as u32) << 8) | ((b as u32) << 16)
}

fn get_palette(theme_name: &str) -> ThemePalette {
    if theme_name.eq_ignore_ascii_case("Claro") {
        ThemePalette {
            is_dark: false,
            bg: rgb(0xF3, 0xF3, 0xF6),
            caption_bg: rgb(0xE6, 0xE2, 0xF2),
            card_border: rgb(0x93, 0x33, 0xEA),
            fg: rgb(0x1A, 0x1A, 0x22),
            title_fg: rgb(0x6D, 0x28, 0xD9),
            accent: rgb(0x7C, 0x3A, 0xED),
            accent_hover: rgb(0x6D, 0x28, 0xD9),
            wine: rgb(0x68, 0x18, 0x2E),
            wine_hover: rgb(0x4E, 0x10, 0x21),
            entry_bg: rgb(0xF7, 0xF5, 0xFC),
            entry_border: rgb(0x8B, 0x5C, 0xF6),
            entry_focus_border: rgb(0x7C, 0x3A, 0xED),
            spin_divider: rgb(0xC4, 0xB5, 0xFD),
            spin_hover_bg: rgb(0xE6, 0xDF, 0xF7),
            spin_arrow: rgb(0x5B, 0x21, 0xB6),
            chk_bg: rgb(0xFF, 0xFF, 0xFF),
            chk_border: rgb(0x8B, 0x5C, 0xF6),
            chk_border_checked: rgb(0x7C, 0x3A, 0xED),
            btn_sec_bg: rgb(0xE5, 0xE5, 0xEA),
            btn_sec_hover: rgb(0xD4, 0xD4, 0xDC),
        }
    } else {
        ThemePalette {
            is_dark: true,
            bg: rgb(0x0F, 0x0A, 0x1C),
            caption_bg: rgb(0x0F, 0x0A, 0x1C),
            card_border: rgb(0x6D, 0x4A, 0xB8),
            fg: rgb(0xF4, 0xF0, 0xFF),
            title_fg: rgb(0xC0, 0x84, 0xFC),
            accent: rgb(0x7C, 0x3A, 0xED),
            accent_hover: rgb(0x6D, 0x28, 0xD9),
            wine: rgb(0x63, 0x16, 0x2C),
            wine_hover: rgb(0x4A, 0x0F, 0x20),
            entry_bg: rgb(0x1B, 0x13, 0x30),
            entry_border: rgb(0x7C, 0x5C, 0xC4),
            entry_focus_border: rgb(0xC0, 0x84, 0xFC),
            spin_divider: rgb(0x3A, 0x2B, 0x5E),
            spin_hover_bg: rgb(0x29, 0x1D, 0x49),
            spin_arrow: rgb(0xC0, 0x84, 0xFC),
            chk_bg: rgb(0x16, 0x0F, 0x29),
            chk_border: rgb(0x9F, 0x8F, 0xEF),
            chk_border_checked: rgb(0xE9, 0xD5, 0xFF),
            btn_sec_bg: rgb(0x24, 0x19, 0x3E),
            btn_sec_hover: rgb(0x32, 0x23, 0x54),
        }
    }
}

fn apply_window_theme(hwnd: HWND, pal: &ThemePalette) {
    unsafe {
        let dark_val: i32 = if pal.is_dark { 1 } else { 0 };
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(20),
            &dark_val as *const _ as *const c_void,
            std::mem::size_of::<i32>() as u32,
        );
        let cap_col: u32 = pal.caption_bg;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(35),
            &cap_col as *const _ as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
        let txt_col: u32 = pal.fg;
        let _ = DwmSetWindowAttribute(
            hwnd,
            DWMWINDOWATTRIBUTE(36),
            &txt_col as *const _ as *const c_void,
            std::mem::size_of::<u32>() as u32,
        );
        if let Some(hicon) = load_app_icon() {
            let _ = SendMessageW(hwnd, WM_SETICON, ICON_BIG_ID, LPARAM(hicon.0 as isize));
            let _ = SendMessageW(hwnd, WM_SETICON, ICON_SMALL_ID, LPARAM(hicon.0 as isize));
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct AppConfig {
    theme: String,
    corner: String,
    show_cpu: bool,
    show_gpu: bool,
    show_fps: bool,
    show_bat: bool,
    autostart: bool,
    start_minimized: bool,
    font_size: i32,
    margin_x: i32,
    margin_top: i32,
    margin_bottom: i32,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            theme: "Oscuro".to_string(),
            corner: "Arriba-Izquierda".to_string(),
            show_cpu: true,
            show_gpu: true,
            show_fps: true,
            show_bat: false,
            autostart: false,
            start_minimized: false,
            font_size: 14,
            margin_x: 12,
            margin_top: 12,
            margin_bottom: 4,
        }
    }
}

fn config_cache() -> &'static Mutex<AppConfig> {
    static CFG: OnceLock<Mutex<AppConfig>> = OnceLock::new();
    CFG.get_or_init(|| Mutex::new(read_config_from_registry_once()))
}

#[derive(Debug, Clone, Default)]
struct SensorState {
    cpu_temp: Option<u32>,
    gpu_temp: Option<u32>,
    fps: Option<u32>,
}

struct ColoredSegment {
    text: String,
    bgr_color: u32,
}

struct DropdownPopupData {
    owner: HWND,
    kind: PopupKind,
    items: Vec<String>,
    item_h: i32,
}

fn runtime_data_dir() -> PathBuf {
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir);
    let dir = base.join("SphereTempMonitor");
    let _ = fs::create_dir_all(&dir);
    dir
}

fn log_debug(msg: &str) {
    let log_file = runtime_data_dir().join("debug_rust.txt");
    if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(log_file) {
        let _ = writeln!(file, "{}", msg);
    }
}

fn child_pids_store() -> &'static Mutex<Vec<u32>> {
    static PIDS: OnceLock<Mutex<Vec<u32>>> = OnceLock::new();
    PIDS.get_or_init(|| Mutex::new(Vec::new()))
}

fn register_child_pid(pid: u32) {
    if let Ok(mut guard) = child_pids_store().lock() {
        if !guard.contains(&pid) {
            guard.push(pid);
        }
    }
}

fn unregister_child_pid(pid: u32) {
    if let Ok(mut guard) = child_pids_store().lock() {
        guard.retain(|&p| p != pid);
    }
}

fn terminate_all_child_processes() {
    SHUTTING_DOWN.store(true, Ordering::SeqCst);
    let pids: Vec<u32> = child_pids_store()
        .lock()
        .map(|mut g| std::mem::take(&mut *g))
        .unwrap_or_default();
    for pid in pids {
        let _ = Command::new("taskkill")
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn ensure_embedded_tool(filename: &str, bytes: &[u8]) -> Option<PathBuf> {
    if bytes.is_empty() {
        return None;
    }
    let bin_dir = runtime_data_dir().join("bin");
    let _ = fs::create_dir_all(&bin_dir);
    let target = bin_dir.join(filename);

    if let Ok(existing) = fs::read(&target) {
        if existing == bytes {
            return Some(target);
        }
    }
    if fs::write(&target, bytes).is_ok() {
        return Some(target);
    }

    let fallback = bin_dir.join(format!("{}_{}", bytes.len(), filename));
    if let Ok(existing) = fs::read(&fallback) {
        if existing == bytes {
            return Some(fallback);
        }
    }
    if fs::write(&fallback, bytes).is_ok() {
        return Some(fallback);
    }
    None
}

fn load_app_icon() -> Option<HICON> {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let res_id = PCWSTR(1usize as *const u16);
        if let Ok(handle) = LoadImageW(hinst, res_id, IMAGE_ICON, 0, 0, LR_DEFAULTSIZE) {
            if !handle.0.is_null() {
                return Some(HICON(handle.0));
            }
        }
        if let Some(path) = ensure_embedded_tool("Icono.ico", EMBEDDED_ICON_ICO) {
            if let Ok(handle) = LoadImageW(
                None,
                PCWSTR(to_wide(&path.display().to_string()).as_ptr()),
                IMAGE_ICON,
                0,
                0,
                LR_LOADFROMFILE,
            ) {
                if !handle.0.is_null() {
                    return Some(HICON(handle.0));
                }
            }
        }
        None
    }
}

fn load_png_bytes_to_hbitmap_premultiplied(
    bytes: &[u8],
    target_w: u32,
    target_h: u32,
) -> Option<HBITMAP> {
    if bytes.is_empty() {
        return None;
    }
    let img = image::load_from_memory(bytes).ok()?;
    let (w, h) = img.dimensions();
    if w == 0 || h == 0 {
        return None;
    }
    let resized = if target_w > 0 && target_h > 0 {
        img.resize_exact(target_w, target_h, FilterType::Lanczos3)
    } else {
        img
    };
    let rgba = resized.into_rgba8();
    let (rw, rh) = rgba.dimensions();

    let mut bgra_premul = Vec::with_capacity((rw * rh * 4) as usize);
    for px in rgba.pixels() {
        let [r, g, b, a] = px.0;
        let af = a as f32 / 255.0;
        let pr = ((r as f32) * af).round().min(255.0) as u8;
        let pg = ((g as f32) * af).round().min(255.0) as u8;
        let pb = ((b as f32) * af).round().min(255.0) as u8;
        bgra_premul.push(pb);
        bgra_premul.push(pg);
        bgra_premul.push(pr);
        bgra_premul.push(a);
    }

    unsafe {
        let hbm = CreateBitmap(rw as i32, rh as i32, 1, 32, None);
        if hbm.is_invalid() {
            return None;
        }
        let mut bmi = BITMAPINFO::default();
        bmi.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: rw as i32,
            biHeight: -(rh as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        };
        let hdc = GetDC(None);
        SetDIBits(
            hdc,
            hbm,
            0,
            rh,
            bgra_premul.as_ptr() as *const c_void,
            &mut bmi,
            DIB_RGB_COLORS,
        );
        let _ = ReleaseDC(None, hdc);
        Some(hbm)
    }
}

fn draw_hbitmap_stretch(hdc: HDC, hbm: HBITMAP, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let mem_dc = CreateCompatibleDC(hdc);
        if mem_dc.is_invalid() {
            return;
        }
        let old_bm = SelectObject(mem_dc, hbm);
        let _ = StretchBlt(hdc, x, y, w, h, mem_dc, 0, 0, w, h, SRCCOPY);
        let _ = SelectObject(mem_dc, old_bm);
        let _ = DeleteDC(mem_dc);
    }
}

fn draw_hbitmap_alpha(hdc: HDC, hbm: HBITMAP, x: i32, y: i32, w: i32, h: i32) {
    unsafe {
        let mem_dc = CreateCompatibleDC(hdc);
        if mem_dc.is_invalid() {
            return;
        }
        let old_bm = SelectObject(mem_dc, hbm);
        let bf = BLENDFUNCTION {
            BlendOp: 0,
            BlendFlags: 0,
            SourceConstantAlpha: 255,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        let _ = AlphaBlend(hdc, x, y, w, h, mem_dc, 0, 0, w, h, bf);
        let _ = SelectObject(mem_dc, old_bm);
        let _ = DeleteDC(mem_dc);
    }
}

fn get_cached_background(is_dark: bool, w: u32, h: u32) -> Option<HBITMAP> {
    static DARK_BG: OnceLock<Mutex<Option<(u32, u32, isize)>>> = OnceLock::new();
    static LIGHT_BG: OnceLock<Mutex<Option<(u32, u32, isize)>>> = OnceLock::new();

    let store = if is_dark {
        DARK_BG.get_or_init(|| Mutex::new(None))
    } else {
        LIGHT_BG.get_or_init(|| Mutex::new(None))
    };

    if let Ok(mut guard) = store.lock() {
        if let Some((cw, ch, raw)) = *guard {
            if cw == w && ch == h && raw != 0 {
                return Some(HBITMAP(raw as *mut _));
            }
            if raw != 0 {
                unsafe {
                    let _ = DeleteObject(HBITMAP(raw as *mut _));
                }
            }
        }
        let png_bytes = if is_dark {
            EMBEDDED_BG_DARK_PNG
        } else {
            EMBEDDED_BG_LIGHT_PNG
        };
        if let Some(hbm) = load_png_bytes_to_hbitmap_premultiplied(png_bytes, w, h) {
            *guard = Some((w, h, hbm.0 as isize));
            return Some(hbm);
        }
    }
    None
}

fn get_cached_logo_100() -> Option<HBITMAP> {
    static LOGO_BM: OnceLock<Mutex<Option<isize>>> = OnceLock::new();
    let store = LOGO_BM.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = store.lock() {
        if let Some(raw) = *guard {
            if raw != 0 {
                return Some(HBITMAP(raw as *mut _));
            }
        }
        if let Some(hbm) = load_png_bytes_to_hbitmap_premultiplied(EMBEDDED_LOGO_PNG, 100, 100) {
            *guard = Some(hbm.0 as isize);
            return Some(hbm);
        }
    }
    None
}

fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn reg_query_value(name: &str) -> Option<String> {
    let out = Command::new("reg")
        .args(["query", REG_KEY_PATH, "/v", name])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with(name) {
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 3 {
                return Some(parts[2..].join(" "));
            }
        }
    }
    None
}

fn reg_read_str(name: &str) -> Option<String> {
    reg_query_value(name)
}

fn reg_read_dword(name: &str) -> Option<u32> {
    let raw = reg_query_value(name)?;
    let cleaned = raw.trim().trim_start_matches("0x").trim_start_matches("0X");
    u32::from_str_radix(cleaned, 16)
        .ok()
        .or_else(|| cleaned.parse::<u32>().ok())
}

fn read_config_from_registry_once() -> AppConfig {
    let mut cfg = AppConfig::default();
    if let Some(t) = reg_read_str("Theme") {
        cfg.theme = t;
    }
    if let Some(c) = reg_read_str("Corner") {
        cfg.corner = c;
    }
    if let Some(v) = reg_read_dword("ShowCpu") {
        cfg.show_cpu = v != 0;
    }
    if let Some(v) = reg_read_dword("ShowGpu") {
        cfg.show_gpu = v != 0;
    }
    if let Some(v) = reg_read_dword("ShowFps") {
        cfg.show_fps = v != 0;
    }
    if let Some(v) = reg_read_dword("ShowBat") {
        cfg.show_bat = v != 0;
    }
    if let Some(v) = reg_read_dword("Autostart") {
        cfg.autostart = v != 0;
    }
    if let Some(v) = reg_read_dword("StartMinimized") {
        cfg.start_minimized = v != 0;
    }
    if let Some(v) = reg_read_dword("FontSize") {
        cfg.font_size = (v as i32).clamp(10, 48);
    }
    if let Some(v) = reg_read_dword("MarginX") {
        cfg.margin_x = (v as i32).clamp(0, 800);
    }
    if let Some(v) = reg_read_dword("MarginTop") {
        cfg.margin_top = (v as i32).clamp(0, 800);
    }
    if let Some(v) = reg_read_dword("MarginBottom") {
        cfg.margin_bottom = (v as i32).clamp(0, 800);
    }
    cfg
}

fn write_config_to_registry_sync(cfg: &AppConfig) {
    let pairs_sz = [("Theme", cfg.theme.as_str()), ("Corner", cfg.corner.as_str())];
    for (k, v) in pairs_sz {
        let _ = Command::new("reg")
            .args(["add", REG_KEY_PATH, "/v", k, "/t", "REG_SZ", "/d", v, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
    let pairs_dw = [
        ("ShowCpu", if cfg.show_cpu { 1u32 } else { 0u32 }),
        ("ShowGpu", if cfg.show_gpu { 1 } else { 0 }),
        ("ShowFps", if cfg.show_fps { 1 } else { 0 }),
        ("ShowBat", if cfg.show_bat { 1 } else { 0 }),
        ("Autostart", if cfg.autostart { 1 } else { 0 }),
        ("StartMinimized", if cfg.start_minimized { 1 } else { 0 }),
        ("FontSize", cfg.font_size.clamp(10, 48) as u32),
        ("MarginX", cfg.margin_x.clamp(0, 800) as u32),
        ("MarginTop", cfg.margin_top.clamp(0, 800) as u32),
        ("MarginBottom", cfg.margin_bottom.clamp(0, 800) as u32),
    ];
    for (k, v) in pairs_dw {
        let vs = v.to_string();
        let _ = Command::new("reg")
            .args(["add", REG_KEY_PATH, "/v", k, "/t", "REG_DWORD", "/d", &vs, "/f"])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

fn persist_config_async(cfg: AppConfig) {
    thread::spawn(move || {
        write_config_to_registry_sync(&cfg);
    });
}

fn get_config() -> AppConfig {
    config_cache()
        .lock()
        .map(|g| g.clone())
        .unwrap_or_else(|_| AppConfig::default())
}

fn set_and_save_config(cfg: AppConfig) {
    if let Ok(mut guard) = config_cache().lock() {
        *guard = cfg.clone();
    }
    persist_config_async(cfg);
}

fn open_url(url: &str) {
    unsafe {
        let op = to_wide("open");
        let target = to_wide(url);
        let _ = ShellExecuteW(
            None,
            PCWSTR(op.as_ptr()),
            PCWSTR(target.as_ptr()),
            None,
            None,
            SW_SHOWNORMAL,
        );
    }
}

fn apply_autostart_task(enabled: bool, minimized: bool) {
    if let Ok(exe_path) = env::current_exe() {
        let min_flag = if minimized { " --minimized" } else { "" };
        let target = format!("\"{}\"{}", exe_path.display(), min_flag);
        thread::spawn(move || {
            if enabled {
                let _ = Command::new("schtasks")
                    .args([
                        "/create",
                        "/f",
                        "/tn",
                        "SphereTempMonitor",
                        "/tr",
                        &target,
                        "/sc",
                        "onlogon",
                        "/rl",
                        "highest",
                    ])
                    .creation_flags(CREATE_NO_WINDOW)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            } else {
                let _ = Command::new("schtasks")
                    .args(["/delete", "/f", "/tn", "SphereTempMonitor"])
                    .creation_flags(CREATE_NO_WINDOW)
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .status();
            }
        });
    }
}

fn temp_color(temp: Option<u32>) -> u32 {
    match temp {
        Some(t) if t > 90 => BGR_HOT,
        Some(t) if t >= 80 => BGR_WARM,
        _ => BGR_NORMAL,
    }
}

fn get_battery_percent() -> Option<u8> {
    unsafe {
        let mut status = SYSTEM_POWER_STATUS::default();
        if GetSystemPowerStatus(&mut status).is_ok() {
            if (status.BatteryFlag & 128) == 0 && status.BatteryLifePercent <= 100 {
                return Some(status.BatteryLifePercent);
            }
        }
    }
    None
}

fn read_nvml_gpu_temp(nvml: &Option<Nvml>) -> Option<u32> {
    let nvml_ref = nvml.as_ref()?;
    let count = nvml_ref.device_count().ok()?;
    for i in 0..count {
        if let Ok(device) = nvml_ref.device_by_index(i) {
            if let Ok(temp) = device.temperature(TemperatureSensor::Gpu) {
                if temp > 10 && temp < 125 {
                    return Some(temp);
                }
            }
        }
    }
    None
}

fn is_pawnio_installed() -> bool {
    let check = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "if (Get-Service -Name 'PawnIO' -ErrorAction SilentlyContinue) { 'OK' } elseif (Get-CimInstance Win32_SystemDriver -Filter \"Name='PawnIO'\" -ErrorAction SilentlyContinue) { 'OK' } else { 'NO' }",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();

    if let Ok(out) = check {
        return String::from_utf8_lossy(&out.stdout)
            .trim()
            .eq_ignore_ascii_case("OK");
    }
    false
}

fn run_embedded_pawnio_installer() {
    if EMBEDDED_PAWNIO_SETUP.is_empty() {
        open_url(PAWNIO_DOWNLOAD_URL);
        return;
    }
    let mut temp_path = env::temp_dir();
    temp_path.push("PawnIO_Setup_SphereTemp.exe");
    if fs::write(&temp_path, EMBEDDED_PAWNIO_SETUP).is_ok() {
        log_debug(&format!(
            "Instalador PawnIO embebido extraído en: {}",
            temp_path.display()
        ));
        let _ = Command::new(&temp_path).spawn();
    } else {
        open_url(PAWNIO_DOWNLOAD_URL);
    }
}

fn is_dotnet_runtime_installed() -> bool {
    let check = Command::new("dotnet")
        .arg("--list-runtimes")
        .creation_flags(CREATE_NO_WINDOW)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .output();

    if let Ok(out) = check {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            for line in txt.lines() {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 2
                    && (parts[0].eq_ignore_ascii_case("Microsoft.NETCore.App")
                        || parts[0].eq_ignore_ascii_case("Microsoft.WindowsDesktop.App"))
                {
                    if let Some(major_str) = parts[1].split('.').next() {
                        if let Ok(major) = major_str.parse::<u32>() {
                            if major >= 8 {
                                return true;
                            }
                        }
                    }
                }
            }
        }
    }
    false
}

fn install_dotnet_via_console() {
    let cmd_script = "echo Descargando e instalando .NET 8 Runtime... && (winget install --id Microsoft.DotNet.DesktopRuntime.8 -e --accept-source-agreements --accept-package-agreements || powershell -NoProfile -Command \"$out = Join-Path $env:TEMP 'dotnet-runtime-8.exe'; Invoke-WebRequest -Uri 'https://aka.ms/dotnet/8.0/windowsdesktop-runtime-win-x64.exe' -OutFile $out; Start-Process -FilePath $out -ArgumentList '/install','/passive','/norestart' -Wait\") && echo. && echo Listo. Presiona una tecla para cerrar... && pause >nul";
    let _ = Command::new("cmd.exe")
        .args(["/c", cmd_script])
        .creation_flags(CREATE_NEW_CONSOLE)
        .spawn();
}

fn check_prerequisites_once() {
    static CHECKED: AtomicBool = AtomicBool::new(false);
    if CHECKED.swap(true, Ordering::SeqCst) {
        return;
    }

    if is_pawnio_installed() {
        log_debug("PawnIO detectado en el sistema");
    } else {
        unsafe {
            let title = to_wide("PawnIO - SphereTempMonitor");
            let body = to_wide(
                "No se detectó PawnIO instalado en este equipo.\n\n\
                 ¿Deseas instalarlo ahora?",
            );
            let res = MessageBoxW(
                None,
                PCWSTR(body.as_ptr()),
                PCWSTR(title.as_ptr()),
                MB_YESNO | MB_ICONQUESTION,
            );
            if res.0 == 6 {
                run_embedded_pawnio_installer();
            }
        }
    }

    if is_dotnet_runtime_installed() {
        log_debug(".NET 8+ Runtime detectado en el sistema");
    } else {
        unsafe {
            let title = to_wide(".NET Runtime - SphereTempMonitor");
            let body = to_wide(
                "No se detectó .NET 8 Runtime en este equipo (necesario para leer la temperatura de CPU).\n\n\
                 ¿Deseas descargarlo e instalarlo por consola ahora?",
            );
            let res = MessageBoxW(
                None,
                PCWSTR(body.as_ptr()),
                PCWSTR(title.as_ptr()),
                MB_YESNO | MB_ICONQUESTION,
            );
            if res.0 == 6 {
                install_dotnet_via_console();
            }
        }
    }
}

fn spawn_cpu_reader(state: Arc<Mutex<SensorState>>) {
    let Some(helper_path) = ensure_embedded_tool("CpuTempReader.exe", EMBEDDED_CPU_READER) else {
        log_debug("CpuTempReader.exe embebido no disponible");
        return;
    };
    log_debug(&format!(
        "CpuTempReader listo en: {}",
        helper_path.display()
    ));

    thread::spawn(move || {
        let my_pid = std::process::id().to_string();
        let mut logged_ok = false;
        let mut logged_gpu_ok = false;
        let mut logged_err = false;

        while !SHUTTING_DOWN.load(Ordering::Relaxed) {
            let child_res = Command::new(&helper_path)
                .args(["--parent", &my_pid])
                .creation_flags(CREATE_NO_WINDOW)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn();

            let Ok(mut child) = child_res else {
                thread::sleep(Duration::from_secs(3));
                continue;
            };

            let child_pid = child.id();
            register_child_pid(child_pid);

            let _stdin_keepalive = child.stdin.take();
            if let Some(stdout) = child.stdout.take() {
                let mut reader = BufReader::new(stdout);
                let mut line = String::new();
                while !SHUTTING_DOWN.load(Ordering::Relaxed)
                    && reader.read_line(&mut line).unwrap_or(0) > 0
                {
                    let trimmed = line.trim();
                    if let Some(rest) = trimmed.strip_prefix("TEMP:") {
                        if let Ok(c) = rest.trim().parse::<u32>() {
                            if c > 15 && c < 115 {
                                if !logged_ok {
                                    log_debug(&format!("CPU helper activo: {}°C", c));
                                    logged_ok = true;
                                }
                                if let Ok(mut guard) = state.lock() {
                                    guard.cpu_temp = Some(c);
                                }
                            }
                        }
                    } else if let Some(rest) = trimmed.strip_prefix("GPU:") {
                        if let Ok(g) = rest.trim().parse::<u32>() {
                            if g > 10 && g < 125 && !NVML_GPU_ACTIVE.load(Ordering::Relaxed) {
                                if !logged_gpu_ok {
                                    log_debug(&format!("GPU multi-marca activa (LHM): {}°C", g));
                                    logged_gpu_ok = true;
                                }
                                if let Ok(mut guard) = state.lock() {
                                    guard.gpu_temp = Some(g);
                                }
                            }
                        }
                    } else if trimmed.starts_with("ERR:") && !logged_err {
                        log_debug(&format!("CpuTempReader aviso: {}", trimmed));
                        logged_err = true;
                    }
                    line.clear();
                }
            }

            let _ = child.kill();
            let _ = child.wait();
            unregister_child_pid(child_pid);

            if !SHUTTING_DOWN.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_secs(3));
            }
        }
    });
}

fn spawn_fps_reader(state: Arc<Mutex<SensorState>>) {
    let Some(pm_path) = ensure_embedded_tool("PresentMon.exe", EMBEDDED_PRESENTMON) else {
        log_debug("PresentMon.exe embebido no disponible");
        return;
    };
    log_debug(&format!("PresentMon listo en: {}", pm_path.display()));

    thread::spawn(move || {
        let arg_sets: [&[&str]; 3] = [
            &["--output_stdout", "--stop_existing_session", "--no_csv"],
            &["--output_stdout", "--stop_existing_session"],
            &["-output_stdout", "-stop_existing_session"],
        ];

        let blocked_apps = [
            "dwm.exe",
            "explorer.exe",
            "searchhost.exe",
            "searchapp.exe",
            "startmenuexperiencehost.exe",
            "shellexperiencehost.exe",
            "textinputhost.exe",
            "applicationframehost.exe",
            "lockapp.exe",
            "spheretempmonitor",
            "spheretempmonitorrust",
            "chrome.exe",
            "msedge.exe",
            "firefox.exe",
            "brave.exe",
            "opera.exe",
            "code.exe",
        ];

        for args in arg_sets {
            if SHUTTING_DOWN.load(Ordering::Relaxed) {
                break;
            }
            let child_res = Command::new(&pm_path)
                .args(args)
                .creation_flags(CREATE_NO_WINDOW)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn();

            let Ok(mut child) = child_res else {
                continue;
            };
            let child_pid = child.id();
            register_child_pid(child_pid);

            let Some(stdout) = child.stdout.take() else {
                let _ = child.kill();
                let _ = child.wait();
                unregister_child_pid(child_pid);
                continue;
            };

            let mut reader = BufReader::new(stdout);
            let mut line = String::new();
            let mut app_idx: Option<usize> = None;
            let mut ms_idx: Option<usize> = None;
            let mut got_header = false;
            let mut logged_header = false;

            let mut frame_count: u32 = 0;
            let mut window_start = Instant::now();
            let mut last_frame = Instant::now();
            let mut smoothed_fps: Option<f64> = None;

            while !SHUTTING_DOWN.load(Ordering::Relaxed)
                && reader.read_line(&mut line).unwrap_or(0) > 0
            {
                let now = Instant::now();
                if last_frame.elapsed() > Duration::from_millis(1500) {
                    frame_count = 0;
                    smoothed_fps = None;
                    window_start = now;
                    if let Ok(mut guard) = state.lock() {
                        guard.fps = None;
                    }
                }

                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    let cols: Vec<&str> = trimmed.split(',').map(|s| s.trim()).collect();
                    if ms_idx.is_none() {
                        for (i, col) in cols.iter().enumerate() {
                            let cl = col.to_lowercase();
                            if cl == "application" || cl == "processname" {
                                app_idx = Some(i);
                            } else if cl.contains("msbetweenpresents")
                                || cl.contains("frametime")
                                || cl.contains("msbetweenframe")
                            {
                                ms_idx = Some(i);
                            }
                        }
                        if ms_idx.is_some() {
                            got_header = true;
                            if !logged_header {
                                log_debug(&format!("PresentMon CSV activo: {}", trimmed));
                                logged_header = true;
                            }
                        }
                    } else if let Some(m_i) = ms_idx {
                        if cols.len() > m_i {
                            let mut skip = false;
                            if let Some(a_i) = app_idx {
                                if cols.len() > a_i {
                                    let app_l = cols[a_i].to_lowercase();
                                    if app_l.is_empty()
                                        || blocked_apps.iter().any(|b| app_l.contains(b))
                                    {
                                        skip = true;
                                    }
                                }
                            } else {
                                skip = true;
                            }

                            if !skip {
                                if let Ok(ms) = cols[m_i].parse::<f64>() {
                                    if ms >= 2.5 && ms <= 250.0 {
                                        frame_count += 1;
                                        last_frame = now;
                                        let elapsed = now.duration_since(window_start).as_secs_f64();
                                        if elapsed >= 1.0 && frame_count >= 4 {
                                            let raw_fps = (frame_count as f64) / elapsed;
                                            let next_smooth = match smoothed_fps {
                                                Some(prev) => (prev * 0.65) + (raw_fps * 0.35),
                                                None => raw_fps,
                                            };
                                            smoothed_fps = Some(next_smooth);
                                            let display_fps =
                                                next_smooth.round().clamp(1.0, 500.0) as u32;

                                            if let Ok(mut guard) = state.lock() {
                                                guard.fps = Some(display_fps);
                                            }
                                            frame_count = 0;
                                            window_start = now;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                line.clear();
            }

            let _ = child.kill();
            let _ = child.wait();
            unregister_child_pid(child_pid);
            if got_header {
                break;
            }
        }
    });
}

fn spawn_sensor_loop(state: Arc<Mutex<SensorState>>) {
    thread::spawn(move || {
        check_prerequisites_once();
        spawn_cpu_reader(state.clone());
        let mut nvml = Nvml::init().ok();

        while !SHUTTING_DOWN.load(Ordering::Relaxed) {
            if nvml.is_none() {
                nvml = Nvml::init().ok();
            }

            let gpu_t = read_nvml_gpu_temp(&nvml);

            if let Some(g) = gpu_t {
                NVML_GPU_ACTIVE.store(true, Ordering::Relaxed);
                if let Ok(mut guard) = state.lock() {
                    guard.gpu_temp = Some(g);
                }
            } else {
                NVML_GPU_ACTIVE.store(false, Ordering::Relaxed);
            }

            thread::sleep(Duration::from_secs(1));
        }
    });
}

fn build_segments(cfg: &AppConfig, sensors: &SensorState) -> Vec<ColoredSegment> {
    let mut raw: Vec<(String, u32)> = Vec::new();

    if cfg.show_cpu {
        let label = match sensors.cpu_temp {
            Some(t) => format!("CPU: {}°C", t),
            None => "CPU: --°C".to_string(),
        };
        raw.push((label, temp_color(sensors.cpu_temp)));
    }

    if cfg.show_gpu {
        let label = match sensors.gpu_temp {
            Some(t) => format!("GPU: {}°C", t),
            None => "GPU: --°C".to_string(),
        };
        raw.push((label, temp_color(sensors.gpu_temp)));
    }

    if cfg.show_fps {
        let label = match sensors.fps {
            Some(f) if f > 0 => format!("{} FPS", f),
            _ => "-- FPS".to_string(),
        };
        raw.push((label, BGR_NORMAL));
    }

    if cfg.show_bat {
        match get_battery_percent() {
            Some(pct) => {
                let col = if pct <= 20 { BGR_HOT } else { BGR_NORMAL };
                raw.push((format!("BAT: {}%", pct), col));
            }
            None => raw.push(("BAT: --%".to_string(), BGR_NORMAL)),
        }
    }

    let mut segments = Vec::new();
    for (idx, (txt, col)) in raw.into_iter().enumerate() {
        if idx > 0 {
            segments.push(ColoredSegment {
                text: " | ".to_string(),
                bgr_color: BGR_NORMAL,
            });
        }
        segments.push(ColoredSegment {
            text: txt,
            bgr_color: col,
        });
    }
    segments
}

fn total_text_len(segments: &[ColoredSegment]) -> usize {
    segments.iter().map(|s| s.text.chars().count()).sum()
}

fn calculate_window_rect(cfg: &AppConfig, text_len: usize) -> (i32, i32, i32, i32) {
    let font_sz = cfg.font_size.clamp(10, 48);
    let width = ((text_len as i32) * (font_sz / 2 + 5) + 40).max(160);
    let height = (font_sz * 2) + 16;

    let sw = unsafe { GetSystemMetrics(SM_CXSCREEN) };
    let sh = unsafe { GetSystemMetrics(SM_CYSCREEN) };

    let (x, y) = match cfg.corner.as_str() {
        "Arriba-Izquierda" => (cfg.margin_x, cfg.margin_top),
        "Arriba-Derecha" => (sw - width - cfg.margin_x, cfg.margin_top),
        "Abajo-Izquierda" => (cfg.margin_x, sh - height - cfg.margin_bottom),
        _ => (sw - width - cfg.margin_x, sh - height - cfg.margin_bottom),
    };
    (x, y, width, height)
}

#[derive(Default)]
struct OverlayRenderCache {
    rect: (i32, i32, i32, i32),
    visible: bool,
    signature: String,
    initialized: bool,
}

fn overlay_render_cache() -> &'static Mutex<OverlayRenderCache> {
    static CACHE: OnceLock<Mutex<OverlayRenderCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(OverlayRenderCache::default()))
}

fn build_overlay_signature(cfg: &AppConfig, segs: &[ColoredSegment]) -> String {
    let mut sig = format!("f={};", cfg.font_size.clamp(10, 48));
    for seg in segs {
        sig.push_str(&seg.text);
        sig.push('#');
        sig.push_str(&seg.bgr_color.to_string());
        sig.push('|');
    }
    sig
}

fn keep_overlay_topmost(hwnd: HWND) {
    unsafe {
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        );
    }
}

fn apply_overlay_now() {
    unsafe {
        if let Ok(ov_raw) = overlay_hwnd_store().lock() {
            if *ov_raw != 0 {
                let hwnd = HWND(*ov_raw as *mut _);
                let cfg = get_config();
                let snap = current_sensor_state().lock().map(|g| g.clone()).unwrap_or_default();
                let segs = build_segments(&cfg, &snap);
                let rect = calculate_window_rect(&cfg, total_text_len(&segs));
                let visible = OVERLAY_VISIBLE.load(Ordering::Relaxed);
                let sig = build_overlay_signature(&cfg, &segs);

                let (need_pos, need_paint) = if let Ok(mut cache) = overlay_render_cache().lock() {
                    let pos_changed = !cache.initialized || cache.rect != rect || cache.visible != visible;
                    let paint_changed = !cache.initialized || cache.signature != sig || pos_changed;
                    cache.rect = rect;
                    cache.visible = visible;
                    cache.signature = sig;
                    cache.initialized = true;
                    (pos_changed, paint_changed)
                } else {
                    (true, true)
                };

                if need_pos {
                    let (x, y, w, h) = rect;
                    let show_flag = if visible {
                        SWP_SHOWWINDOW
                    } else {
                        SWP_HIDEWINDOW
                    };
                    let _ = SetWindowPos(
                        hwnd,
                        HWND_TOPMOST,
                        x,
                        y,
                        w,
                        h,
                        SWP_NOACTIVATE | show_flag,
                    );
                }

                if need_paint && visible {
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
        }
    }
}

fn current_sensor_state() -> Arc<Mutex<SensorState>> {
    static STATE: OnceLock<Arc<Mutex<SensorState>>> = OnceLock::new();
    STATE
        .get_or_init(|| Arc::new(Mutex::new(SensorState::default())))
        .clone()
}

fn overlay_hwnd_store() -> &'static Mutex<isize> {
    static OVERLAY_HWND: OnceLock<Mutex<isize>> = OnceLock::new();
    OVERLAY_HWND.get_or_init(|| Mutex::new(0))
}

fn settings_hwnd_store() -> &'static Mutex<isize> {
    static SETTINGS_HWND: OnceLock<Mutex<isize>> = OnceLock::new();
    SETTINGS_HWND.get_or_init(|| Mutex::new(0))
}

fn add_tray_icon(hwnd: HWND) {
    unsafe {
        let hicon = load_app_icon()
            .unwrap_or_else(|| LoadIconW(None, IDI_APPLICATION).unwrap_or_default());
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ICON_ID,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP,
            uCallbackMessage: WM_TRAY_ICON,
            hIcon: hicon,
            ..Default::default()
        };
        let tip = to_wide("SphereTempMonitor");
        let len = tip.len().min(nid.szTip.len());
        nid.szTip[..len].copy_from_slice(&tip[..len]);
        let _ = Shell_NotifyIconW(NIM_ADD, &nid);
    }
}

fn remove_tray_icon(hwnd: HWND) {
    unsafe {
        let nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ICON_ID,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
    }
}

fn show_tray_menu(hwnd: HWND) {
    unsafe {
        if let Ok(hmenu) = CreatePopupMenu() {
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                CMD_OPEN_SETTINGS,
                PCWSTR(to_wide("Abrir SphereTempMonitor").as_ptr()),
            );
            let toggle_txt = if OVERLAY_VISIBLE.load(Ordering::Relaxed) {
                "Ocultar Overlay"
            } else {
                "Mostrar Overlay"
            };
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                CMD_TOGGLE_OVERLAY,
                PCWSTR(to_wide(toggle_txt).as_ptr()),
            );
            let _ = AppendMenuW(
                hmenu,
                MF_STRING,
                CMD_EXIT_APP,
                PCWSTR(to_wide("Cerrar completamente").as_ptr()),
            );

            let mut pt = POINT::default();
            let _ = GetCursorPos(&mut pt);
            let _ = SetForegroundWindow(hwnd);
            let _ = TrackPopupMenu(
                hmenu,
                TPM_LEFTALIGN | TPM_BOTTOMALIGN,
                pt.x,
                pt.y,
                0,
                hwnd,
                None,
            );
            let _ = DestroyMenu(hmenu);
        }
    }
}

fn draw_rounded_box(hdc: HDC, r: RECT, radius: i32, fill_col: Option<u32>, border_col: u32) {
    unsafe {
        let pen = CreatePen(PS_SOLID, 1, COLORREF(border_col));
        let old_p = SelectObject(hdc, pen);
        let old_b = match fill_col {
            Some(c) => {
                let brush = CreateSolidBrush(COLORREF(c));
                let prev = SelectObject(hdc, brush);
                let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
                let _ = SelectObject(hdc, prev);
                let _ = DeleteObject(brush);
                prev
            }
            None => {
                let null_b = GetStockObject(NULL_BRUSH);
                let prev = SelectObject(hdc, null_b);
                let _ = RoundRect(hdc, r.left, r.top, r.right, r.bottom, radius, radius);
                prev
            }
        };
        let _ = SelectObject(hdc, old_b);
        let _ = SelectObject(hdc, old_p);
        let _ = DeleteObject(pen);
    }
}

fn draw_checkbox_row(
    hdc: HDC,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    text: &str,
    checked: bool,
    pal: &ThemePalette,
) {
    unsafe {
        let box_sz = 16;
        let bx = x + 2;
        let by = y + ((h - box_sz) / 2);
        let box_rect = RECT {
            left: bx,
            top: by,
            right: bx + box_sz,
            bottom: by + box_sz,
        };

        let fill = if checked { pal.accent } else { pal.chk_bg };
        let border = if checked {
            pal.chk_border_checked
        } else {
            pal.chk_border
        };
        draw_rounded_box(hdc, box_rect, 5, Some(fill), border);

        if checked {
            let check_pen = CreatePen(PS_SOLID, 2, COLORREF(rgb(255, 255, 255)));
            let old_p = SelectObject(hdc, check_pen);
            let _ = MoveToEx(hdc, bx + 3, by + 8, None);
            let _ = LineTo(hdc, bx + 7, by + 12);
            let _ = LineTo(hdc, bx + 13, by + 4);
            let _ = SelectObject(hdc, old_p);
            let _ = DeleteObject(check_pen);
        }

        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(pal.fg));
        let mut txt_rect = RECT {
            left: bx + box_sz + 10,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        let mut w_txt: Vec<u16> = text.encode_utf16().collect();
        let _ = DrawTextW(
            hdc,
            &mut w_txt,
            &mut txt_rect,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );
    }
}

fn draw_selector_capsule(
    hdc: HDC,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    value_text: &str,
    hovered: bool,
    pal: &ThemePalette,
) {
    unsafe {
        let outer = RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        let fill = if hovered { pal.spin_hover_bg } else { pal.entry_bg };
        draw_rounded_box(hdc, outer, 8, Some(fill), pal.entry_border);

        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(pal.fg));
        let mut tr = RECT {
            left: x + 10,
            top: y,
            right: x + w - 22,
            bottom: y + h,
        };
        let mut w_val: Vec<u16> = value_text.encode_utf16().collect();
        let _ = DrawTextW(
            hdc,
            &mut w_val,
            &mut tr,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );

        let ax = x + w - 12;
        let ay = y + (h / 2) - 1;
        let pen = CreatePen(PS_SOLID, 2, COLORREF(pal.spin_arrow));
        let old_p = SelectObject(hdc, pen);
        let _ = MoveToEx(hdc, ax - 4, ay - 1, None);
        let _ = LineTo(hdc, ax, ay + 3);
        let _ = LineTo(hdc, ax + 4, ay - 1);
        let _ = SelectObject(hdc, old_p);
        let _ = DeleteObject(pen);
    }
}

fn draw_integrated_spin_capsule(
    hdc: HDC,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
    value: i32,
    focused: bool,
    mouse_x: i32,
    mouse_y: i32,
    pal: &ThemePalette,
) {
    unsafe {
        let spin_w = 18;
        let split_x = x + w - spin_w;
        let half_y = y + (h / 2);

        let outer = RECT {
            left: x,
            top: y,
            right: x + w,
            bottom: y + h,
        };
        let border = if focused {
            pal.entry_focus_border
        } else {
            pal.entry_border
        };
        draw_rounded_box(hdc, outer, 8, Some(pal.entry_bg), border);

        let hover_up = mouse_x >= split_x && mouse_x <= x + w && mouse_y >= y && mouse_y < half_y;
        let hover_dn = mouse_x >= split_x && mouse_x <= x + w && mouse_y >= half_y && mouse_y <= y + h;

        if hover_up {
            let b = CreateSolidBrush(COLORREF(pal.spin_hover_bg));
            let r = RECT {
                left: split_x + 1,
                top: y + 1,
                right: x + w - 1,
                bottom: half_y,
            };
            let _ = FillRect(hdc, &r, b);
            let _ = DeleteObject(b);
        } else if hover_dn {
            let b = CreateSolidBrush(COLORREF(pal.spin_hover_bg));
            let r = RECT {
                left: split_x + 1,
                top: half_y,
                right: x + w - 1,
                bottom: y + h - 1,
            };
            let _ = FillRect(hdc, &r, b);
            let _ = DeleteObject(b);
        }

        let div_pen = CreatePen(PS_SOLID, 1, COLORREF(pal.spin_divider));
        let old_p = SelectObject(hdc, div_pen);
        let _ = MoveToEx(hdc, split_x, y + 3, None);
        let _ = LineTo(hdc, split_x, y + h - 3);
        let _ = MoveToEx(hdc, split_x + 2, half_y, None);
        let _ = LineTo(hdc, x + w - 2, half_y);
        let _ = SelectObject(hdc, old_p);
        let _ = DeleteObject(div_pen);

        let arr_pen = CreatePen(PS_SOLID, 2, COLORREF(pal.spin_arrow));
        let old_a = SelectObject(hdc, arr_pen);

        let cx = split_x + (spin_w / 2);
        let cy_up = y + ((half_y - y) / 2);
        let _ = MoveToEx(hdc, cx - 3, cy_up + 1, None);
        let _ = LineTo(hdc, cx, cy_up - 2);
        let _ = LineTo(hdc, cx + 3, cy_up + 1);

        let cy_dn = half_y + ((y + h - half_y) / 2);
        let _ = MoveToEx(hdc, cx - 3, cy_dn - 1, None);
        let _ = LineTo(hdc, cx, cy_dn + 2);
        let _ = LineTo(hdc, cx + 3, cy_dn - 1);

        let _ = SelectObject(hdc, old_a);
        let _ = DeleteObject(arr_pen);

        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(pal.fg));
        let mut num_rect = RECT {
            left: x + 2,
            top: y,
            right: split_x - 2,
            bottom: y + h,
        };
        let mut w_val: Vec<u16> = value.to_string().encode_utf16().collect();
        let _ = DrawTextW(
            hdc,
            &mut w_val,
            &mut num_rect,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );
    }
}

fn draw_pill_button(
    hdc: HDC,
    r: RECT,
    canvas_bg: u32,
    text: &str,
    fill_col: u32,
    border_col: u32,
    text_col: u32,
    radius: i32,
) {
    unsafe {
        let bg_brush = CreateSolidBrush(COLORREF(canvas_bg));
        let _ = FillRect(hdc, &r, bg_brush);
        let _ = DeleteObject(bg_brush);

        draw_rounded_box(hdc, r, radius, Some(fill_col), border_col);
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(text_col));
        let mut tr = r;
        let mut w_txt: Vec<u16> = text.encode_utf16().collect();
        let _ = DrawTextW(
            hdc,
            &mut w_txt,
            &mut tr,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );
    }
}

fn draw_transparent_action_button(
    hdc: HDC,
    parent_hwnd: HWND,
    r: RECT,
    text: &str,
    pressed: bool,
    hovered: bool,
    pal: &ThemePalette,
) {
    unsafe {
        let mut parent_client = RECT::default();
        let _ = GetClientRect(parent_hwnd, &mut parent_client);
        let pw = (parent_client.right - parent_client.left).max(1) as u32;
        let ph = (parent_client.bottom - parent_client.top).max(1) as u32;

        if let Some(bg_bm) = get_cached_background(pal.is_dark, pw, ph) {
            let mem_dc = CreateCompatibleDC(hdc);
            if !mem_dc.is_invalid() {
                let old_bm = SelectObject(mem_dc, bg_bm);
                let _ = StretchBlt(
                    hdc,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    mem_dc,
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SRCCOPY,
                );
                let _ = SelectObject(mem_dc, old_bm);
                let _ = DeleteDC(mem_dc);
            }
        } else {
            let bg_brush = CreateSolidBrush(COLORREF(pal.bg));
            let _ = FillRect(hdc, &r, bg_brush);
            let _ = DeleteObject(bg_brush);
        }

        let btn_fill: Option<u32> = if pressed {
            Some(pal.accent)
        } else if hovered {
            Some(pal.spin_hover_bg)
        } else {
            None
        };
        let txt_col = if pressed { rgb(255, 255, 255) } else { pal.fg };
        draw_rounded_box(hdc, r, 16, btn_fill, pal.entry_border);
        let _ = SetBkMode(hdc, TRANSPARENT);
        let _ = SetTextColor(hdc, COLORREF(txt_col));
        let mut tr = r;
        let mut w_txt: Vec<u16> = text.encode_utf16().collect();
        let _ = DrawTextW(
            hdc,
            &mut w_txt,
            &mut tr,
            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );
    }
}

unsafe extern "system" fn dark_dropdown_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let cfg = get_config();
    let pal = get_palette(&cfg.theme);

    match msg {
        WM_PAINT => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DropdownPopupData;
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            draw_rounded_box(hdc, client, 8, Some(pal.entry_bg), pal.entry_border);

            if !ptr.is_null() {
                let data = &*ptr;
                let hover_idx = POPUP_HOVER_IDX.load(Ordering::Relaxed);
                let font_name = to_wide("Segoe UI");
                let hfont = CreateFontW(
                    -14,
                    0,
                    0,
                    0,
                    FW_NORMAL.0 as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET.0 as u32,
                    OUT_DEFAULT_PRECIS.0 as u32,
                    CLIP_DEFAULT_PRECIS.0 as u32,
                    CLEARTYPE_QUALITY.0 as u32,
                    (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                    PCWSTR(font_name.as_ptr()),
                );
                let old_f = SelectObject(hdc, hfont);
                let _ = SetBkMode(hdc, TRANSPARENT);

                for (i, item) in data.items.iter().enumerate() {
                    let top = 2 + (i as i32) * data.item_h;
                    let bot = top + data.item_h;
                    let row = RECT {
                        left: 3,
                        top,
                        right: client.right - 3,
                        bottom: bot,
                    };
                    let is_hov = (i as i32) == hover_idx;
                    if is_hov {
                        draw_rounded_box(hdc, row, 6, Some(pal.accent), pal.accent);
                        let _ = SetTextColor(hdc, COLORREF(rgb(255, 255, 255)));
                    } else {
                        let _ = SetTextColor(hdc, COLORREF(pal.fg));
                    }
                    let mut tr = RECT {
                        left: row.left + 8,
                        top: row.top,
                        right: row.right - 6,
                        bottom: row.bottom,
                    };
                    let mut w_s: Vec<u16> = item.encode_utf16().collect();
                    let _ = DrawTextW(
                        hdc,
                        &mut w_s,
                        &mut tr,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                    );
                }

                let _ = SelectObject(hdc, old_f);
                let _ = DeleteObject(hfont);
            }

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_MOUSEMOVE => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DropdownPopupData;
            if !ptr.is_null() {
                let data = &*ptr;
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                let idx = if y >= 2 {
                    let i = (y - 2) / data.item_h;
                    if i >= 0 && (i as usize) < data.items.len() {
                        i
                    } else {
                        -1
                    }
                } else {
                    -1
                };
                if POPUP_HOVER_IDX.swap(idx, Ordering::Relaxed) != idx {
                    let _ = InvalidateRect(hwnd, None, false);
                }
            }
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DropdownPopupData;
            if !ptr.is_null() {
                let data = Box::from_raw(ptr);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
                if y >= 2 {
                    let i = ((y - 2) / data.item_h) as usize;
                    if i < data.items.len() {
                        let cmd_id = match data.kind {
                            PopupKind::Theme => {
                                if i == 0 {
                                    CMD_THEME_DARK
                                } else {
                                    CMD_THEME_LIGHT
                                }
                            }
                            PopupKind::Corner => match i {
                                0 => CMD_POS_TL,
                                1 => CMD_POS_TR,
                                2 => CMD_POS_BL,
                                _ => CMD_POS_BR,
                            },
                        };
                        let _ = PostMessageW(data.owner, WM_COMMAND, WPARAM(cmd_id), LPARAM(0));
                    }
                }
            }
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_ACTIVATE => {
            if (wparam.0 & 0xFFFF) == 0 {
                let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut DropdownPopupData;
                if !ptr.is_null() {
                    let _ = Box::from_raw(ptr);
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                }
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn open_dark_dropdown(
    owner: HWND,
    kind: PopupKind,
    items: &[&str],
    client_x: i32,
    client_y: i32,
    w: i32,
) {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = to_wide("SphereTempMonitorDarkDropRS");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(dark_dropdown_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hbrBackground: HBRUSH(null_mut()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let item_h = 26;
        let h = 4 + (items.len() as i32) * item_h;
        let mut pt = POINT {
            x: client_x,
            y: client_y,
        };
        let _ = ClientToScreen(owner, &mut pt);

        POPUP_HOVER_IDX.store(-1, Ordering::Relaxed);

        let data = Box::new(DropdownPopupData {
            owner,
            kind,
            items: items.iter().map(|s| s.to_string()).collect(),
            item_h,
        });
        let raw_ptr = Box::into_raw(data);

        if let Ok(pop) = CreateWindowExW(
            WS_EX_TOPMOST,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("").as_ptr()),
            WS_POPUP,
            pt.x,
            pt.y,
            w,
            h,
            owner,
            None,
            hinst,
            None,
        ) {
            SetWindowLongPtrW(pop, GWLP_USERDATA, raw_ptr as isize);
            let _ = ShowWindow(pop, SW_SHOW);
            let _ = SetForegroundWindow(pop);
            let _ = UpdateWindow(pop);
        } else {
            let _ = Box::from_raw(raw_ptr);
        }
    }
}

fn adjust_active_field(hwnd: HWND, delta: i32) {
    let field = get_active_field();
    if field == ActiveField::None {
        return;
    }
    let mut cfg = get_config();
    match field {
        ActiveField::Font => cfg.font_size = (cfg.font_size + delta).clamp(10, 48),
        ActiveField::MarginX => cfg.margin_x = (cfg.margin_x + delta).clamp(0, 800),
        ActiveField::MarginTop => cfg.margin_top = (cfg.margin_top + delta).clamp(0, 800),
        ActiveField::MarginBot => cfg.margin_bottom = (cfg.margin_bottom + delta).clamp(0, 800),
        ActiveField::None => {}
    }
    set_and_save_config(cfg);
    unsafe {
        let _ = InvalidateRect(hwnd, None, false);
    }
    apply_overlay_now();
}

fn push_digit_to_active_field(hwnd: HWND, digit: i32) {
    let field = get_active_field();
    if field == ActiveField::None {
        return;
    }
    let mut cfg = get_config();
    match field {
        ActiveField::Font => cfg.font_size = ((cfg.font_size * 10) + digit).clamp(10, 48),
        ActiveField::MarginX => cfg.margin_x = ((cfg.margin_x * 10) + digit).clamp(0, 800),
        ActiveField::MarginTop => cfg.margin_top = ((cfg.margin_top * 10) + digit).clamp(0, 800),
        ActiveField::MarginBot => cfg.margin_bottom = ((cfg.margin_bottom * 10) + digit).clamp(0, 800),
        ActiveField::None => {}
    }
    set_and_save_config(cfg);
    unsafe {
        let _ = InvalidateRect(hwnd, None, false);
    }
    apply_overlay_now();
}

fn backspace_active_field(hwnd: HWND) {
    let field = get_active_field();
    if field == ActiveField::None {
        return;
    }
    let mut cfg = get_config();
    match field {
        ActiveField::Font => cfg.font_size = (cfg.font_size / 10).clamp(10, 48),
        ActiveField::MarginX => cfg.margin_x = (cfg.margin_x / 10).clamp(0, 800),
        ActiveField::MarginTop => cfg.margin_top = (cfg.margin_top / 10).clamp(0, 800),
        ActiveField::MarginBot => cfg.margin_bottom = (cfg.margin_bottom / 10).clamp(0, 800),
        ActiveField::None => {}
    }
    set_and_save_config(cfg);
    unsafe {
        let _ = InvalidateRect(hwnd, None, false);
    }
    apply_overlay_now();
}

fn restart_application_now() {
    terminate_all_child_processes();
    if let Ok(exe_path) = env::current_exe() {
        let args: Vec<String> = env::args().skip(1).collect();
        let _ = Command::new(&exe_path).args(&args).spawn();
    }
    unsafe {
        if let Ok(ov_raw) = overlay_hwnd_store().lock() {
            if *ov_raw != 0 {
                let ov_hwnd = HWND(*ov_raw as *mut _);
                remove_tray_icon(ov_hwnd);
                let _ = DestroyWindow(ov_hwnd);
            }
        }
        PostQuitMessage(0);
    }
}

unsafe extern "system" fn restart_notice_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let cfg = get_config();
    let pal = get_palette(&cfg.theme);

    match msg {
        WM_CREATE => {
            apply_window_theme(hwnd, &pal);
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let font_name = to_wide("Segoe UI");
            let hfont = CreateFontW(
                -13,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );

            let b = CreateWindowExW(
                Default::default(),
                PCWSTR(to_wide("BUTTON").as_ptr()),
                PCWSTR(to_wide("Aceptar").as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | (BS_OWNERDRAW as u32) | WS_TABSTOP.0),
                166,
                76,
                104,
                32,
                hwnd,
                HMENU(ID_RST_OK as isize as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            let _ = SendMessageW(b, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
            LRESULT(0)
        }
        WM_PAINT => {
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            let bg_brush = CreateSolidBrush(COLORREF(pal.bg));
            let _ = FillRect(hdc, &client, bg_brush);
            let _ = DeleteObject(bg_brush);

            let font_name = to_wide("Segoe UI");
            let hfont = CreateFontW(
                -14,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );
            let old_f = SelectObject(hdc, hfont);
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, COLORREF(pal.fg));

            let mut tr1 = RECT {
                left: 16,
                top: 14,
                right: 420,
                bottom: 36,
            };
            let mut w1: Vec<u16> = "Configuración de fábrica restaurada."
                .encode_utf16()
                .collect();
            let _ = DrawTextW(
                hdc,
                &mut w1,
                &mut tr1,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );

            let mut tr2 = RECT {
                left: 16,
                top: 38,
                right: 420,
                bottom: 62,
            };
            let mut w2: Vec<u16> = "El programa se va a reiniciar ahora."
                .encode_utf16()
                .collect();
            let _ = DrawTextW(
                hdc,
                &mut w2,
                &mut tr2,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );

            let _ = SelectObject(hdc, old_f);
            let _ = DeleteObject(hfont);

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DRAWITEM => {
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            let pressed = (dis.itemState.0 & ODS_SELECTED.0) != 0;
            let fill = if pressed { pal.accent_hover } else { pal.accent };
            draw_pill_button(
                dis.hDC,
                dis.rcItem,
                pal.bg,
                "Aceptar",
                fill,
                fill,
                rgb(255, 255, 255),
                22,
            );
            LRESULT(1)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32;
            if id == ID_RST_OK {
                let _ = DestroyWindow(hwnd);
                restart_application_now();
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            restart_application_now();
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn show_styled_restart_notice(parent_hwnd: HWND) {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = to_wide("SphereTempMonitorRestartDlgRS");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(restart_notice_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hbrBackground: HBRUSH(null_mut()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let mut pr = RECT::default();
        let _ = GetWindowRect(parent_hwnd, &mut pr);
        let w = 436;
        let h = 152;
        let x = pr.left + ((pr.right - pr.left - w) / 2);
        let y = pr.top + ((pr.bottom - pr.top - h) / 2);

        if let Ok(dlg) = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("Reiniciando SphereTempMonitor").as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            x,
            y,
            w,
            h,
            parent_hwnd,
            None,
            hinst,
            None,
        ) {
            let _ = ShowWindow(dlg, SW_SHOW);
            let _ = UpdateWindow(dlg);
        } else {
            restart_application_now();
        }
    }
}

unsafe extern "system" fn reset_dialog_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let cfg = get_config();
    let pal = get_palette(&cfg.theme);

    match msg {
        WM_CREATE => {
            apply_window_theme(hwnd, &pal);
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let font_name = to_wide("Segoe UI");
            let hfont = CreateFontW(
                -13,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );

            let make_btn = |text: &str, x: i32, y: i32, w: i32, h: i32, id: i32| {
                let b = CreateWindowExW(
                    Default::default(),
                    PCWSTR(to_wide("BUTTON").as_ptr()),
                    PCWSTR(to_wide(text).as_ptr()),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | (BS_OWNERDRAW as u32) | WS_TABSTOP.0),
                    x,
                    y,
                    w,
                    h,
                    hwnd,
                    HMENU(id as isize as *mut _),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                let _ = SendMessageW(b, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
            };

            make_btn("Sí", 104, 74, 102, 32, ID_RST_YES);
            make_btn("No", 224, 74, 102, 32, ID_RST_NO);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            let bg_brush = CreateSolidBrush(COLORREF(pal.bg));
            let _ = FillRect(hdc, &client, bg_brush);
            let _ = DeleteObject(bg_brush);

            let font_name = to_wide("Segoe UI");
            let hfont = CreateFontW(
                -15,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );
            let old_f = SelectObject(hdc, hfont);
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, COLORREF(pal.fg));
            let mut tr = RECT {
                left: 16,
                top: 18,
                right: 416,
                bottom: 52,
            };
            let mut w_q: Vec<u16> = "estas seguro que quieres restaurar a config de fabrica?"
                .encode_utf16()
                .collect();
            let _ = DrawTextW(
                hdc,
                &mut w_q,
                &mut tr,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            let _ = SelectObject(hdc, old_f);
            let _ = DeleteObject(hfont);

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DRAWITEM => {
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            let id = dis.CtlID as i32;
            let pressed = (dis.itemState.0 & ODS_SELECTED.0) != 0;
            let (txt, fill, border, fg) = match id {
                ID_RST_YES => (
                    "Sí",
                    if pressed { pal.accent_hover } else { pal.accent },
                    if pressed { pal.accent_hover } else { pal.accent },
                    rgb(255, 255, 255),
                ),
                _ => (
                    "No",
                    if pressed { pal.btn_sec_hover } else { pal.btn_sec_bg },
                    pal.entry_border,
                    pal.fg,
                ),
            };
            draw_pill_button(dis.hDC, dis.rcItem, pal.bg, txt, fill, border, fg, 22);
            LRESULT(1)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32;
            let parent_settings = HWND(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut _);
            match id {
                ID_RST_YES => {
                    let def_cfg = AppConfig::default();
                    if let Ok(mut guard) = config_cache().lock() {
                        *guard = def_cfg.clone();
                    }
                    write_config_to_registry_sync(&def_cfg);
                    apply_autostart_task(def_cfg.autostart, def_cfg.start_minimized);

                    let _ = DestroyWindow(hwnd);
                    let notice_owner = if !parent_settings.0.is_null() {
                        parent_settings
                    } else {
                        HWND(null_mut())
                    };
                    show_styled_restart_notice(notice_owner);
                }
                ID_RST_NO => {
                    let _ = DestroyWindow(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn show_styled_reset_dialog(parent_hwnd: HWND) {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = to_wide("SphereTempMonitorResetDlgRS");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(reset_dialog_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hbrBackground: HBRUSH(null_mut()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let mut pr = RECT::default();
        let _ = GetWindowRect(parent_hwnd, &mut pr);
        let w = 436;
        let h = 152;
        let x = pr.left + ((pr.right - pr.left - w) / 2);
        let y = pr.top + ((pr.bottom - pr.top - h) / 2);

        if let Ok(dlg) = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("Restaurar configuración").as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            x,
            y,
            w,
            h,
            parent_hwnd,
            None,
            hinst,
            None,
        ) {
            SetWindowLongPtrW(dlg, GWLP_USERDATA, parent_hwnd.0 as isize);
            let _ = ShowWindow(dlg, SW_SHOW);
            let _ = UpdateWindow(dlg);
        }
    }
}

unsafe extern "system" fn close_dialog_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let cfg = get_config();
    let pal = get_palette(&cfg.theme);

    match msg {
        WM_CREATE => {
            apply_window_theme(hwnd, &pal);
            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let font_name = to_wide("Segoe UI");
            let hfont = CreateFontW(
                -13,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );

            let make_btn = |text: &str, x: i32, y: i32, w: i32, h: i32, id: i32| {
                let b = CreateWindowExW(
                    Default::default(),
                    PCWSTR(to_wide("BUTTON").as_ptr()),
                    PCWSTR(to_wide(text).as_ptr()),
                    WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | (BS_OWNERDRAW as u32) | WS_TABSTOP.0),
                    x,
                    y,
                    w,
                    h,
                    hwnd,
                    HMENU(id as isize as *mut _),
                    hinst,
                    None,
                )
                .unwrap_or_default();
                let _ = SendMessageW(b, WM_SETFONT, WPARAM(hfont.0 as usize), LPARAM(1));
            };

            make_btn("Minimizar a la bandeja", 16, 74, 158, 32, ID_DLG_MIN);
            make_btn("Cerrar completamente", 180, 74, 154, 32, ID_DLG_EXIT);
            make_btn("Cancelar", 340, 74, 76, 32, ID_DLG_CANCEL);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            let bg_brush = CreateSolidBrush(COLORREF(pal.bg));
            let _ = FillRect(hdc, &client, bg_brush);
            let _ = DeleteObject(bg_brush);

            let font_name = to_wide("Segoe UI");
            let hfont = CreateFontW(
                -15,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );
            let old_f = SelectObject(hdc, hfont);
            let _ = SetBkMode(hdc, TRANSPARENT);
            let _ = SetTextColor(hdc, COLORREF(pal.fg));
            let mut tr = RECT {
                left: 16,
                top: 18,
                right: 416,
                bottom: 52,
            };
            let mut w_q: Vec<u16> = "¿Qué deseas hacer con SphereTempMonitor?"
                .encode_utf16()
                .collect();
            let _ = DrawTextW(
                hdc,
                &mut w_q,
                &mut tr,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );
            let _ = SelectObject(hdc, old_f);
            let _ = DeleteObject(hfont);

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DRAWITEM => {
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            let id = dis.CtlID as i32;
            let pressed = (dis.itemState.0 & ODS_SELECTED.0) != 0;
            let (txt, fill, border, fg) = match id {
                ID_DLG_MIN => (
                    "Minimizar a la bandeja",
                    if pressed { pal.accent_hover } else { pal.accent },
                    if pressed { pal.accent_hover } else { pal.accent },
                    rgb(255, 255, 255),
                ),
                ID_DLG_EXIT => (
                    "Cerrar completamente",
                    if pressed { pal.wine_hover } else { pal.wine },
                    if pressed { pal.wine_hover } else { pal.wine },
                    rgb(255, 255, 255),
                ),
                _ => (
                    "Cancelar",
                    if pressed { pal.btn_sec_hover } else { pal.btn_sec_bg },
                    pal.entry_border,
                    pal.fg,
                ),
            };
            draw_pill_button(dis.hDC, dis.rcItem, pal.bg, txt, fill, border, fg, 22);
            LRESULT(1)
        }
        WM_COMMAND => {
            let id = (wparam.0 & 0xFFFF) as i32;
            let parent_settings = HWND(GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut _);
            match id {
                ID_DLG_MIN => {
                    if !parent_settings.0.is_null() {
                        let _ = ShowWindow(parent_settings, SW_HIDE);
                    }
                    let _ = DestroyWindow(hwnd);
                }
                ID_DLG_EXIT => {
                    let _ = DestroyWindow(hwnd);
                    if let Ok(ov_raw) = overlay_hwnd_store().lock() {
                        if *ov_raw != 0 {
                            let _ = PostMessageW(
                                HWND(*ov_raw as *mut _),
                                WM_CLOSE,
                                WPARAM(0),
                                LPARAM(0),
                            );
                        }
                    }
                }
                ID_DLG_CANCEL => {
                    let _ = DestroyWindow(hwnd);
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn show_styled_close_dialog(parent_hwnd: HWND) {
    unsafe {
        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = to_wide("SphereTempMonitorCloseDlgRS");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(close_dialog_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hbrBackground: HBRUSH(null_mut()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let mut pr = RECT::default();
        let _ = GetWindowRect(parent_hwnd, &mut pr);
        let w = 436;
        let h = 152;
        let x = pr.left + ((pr.right - pr.left - w) / 2);
        let y = pr.top + ((pr.bottom - pr.top - h) / 2);

        if let Ok(dlg) = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("Cerrar SphereTempMonitor").as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU,
            x,
            y,
            w,
            h,
            parent_hwnd,
            None,
            hinst,
            None,
        ) {
            SetWindowLongPtrW(dlg, GWLP_USERDATA, parent_hwnd.0 as isize);
            let _ = ShowWindow(dlg, SW_SHOW);
            let _ = UpdateWindow(dlg);
        }
    }
}

fn compute_hover_key(x: i32, y: i32) -> i32 {
    if x >= 16 && x <= 178 && y >= 578 && y <= 614 {
        return 4;
    }
    if x >= 184 && x <= 352 && y >= 578 && y <= 614 {
        return 1;
    }
    if x >= 210 && x <= 340 && y >= 170 && y <= 194 {
        return 2;
    }
    if x >= 182 && x <= 340 && y >= 242 && y <= 266 {
        return 3;
    }
    if x >= 282 && x <= 340 && y >= 275 && y <= 299 {
        return if y < 287 { 11 } else { 12 };
    }
    if x >= 104 && x <= 152 && y >= 307 && y <= 331 {
        return if y < 319 { 21 } else { 22 };
    }
    if x >= 192 && x <= 240 && y >= 307 && y <= 331 {
        return if y < 319 { 31 } else { 32 };
    }
    if x >= 282 && x <= 340 && y >= 307 && y <= 331 {
        return if y < 319 { 41 } else { 42 };
    }
    if x >= 26 && x <= 338 && ((y >= 378 && y <= 476) || (y >= 514 && y <= 564)) {
        return 90;
    }
    0
}

unsafe fn render_settings_scene(
    hdc: HDC,
    hwnd: HWND,
    cw: i32,
    ch: i32,
    cfg: &AppConfig,
    pal: &ThemePalette,
    hover_key: i32,
    win_pt: POINT,
) {
    if let Some(bg_bm) = get_cached_background(pal.is_dark, cw as u32, ch as u32) {
        draw_hbitmap_stretch(hdc, bg_bm, 0, 0, cw, ch);
    } else {
        let bg_brush = CreateSolidBrush(COLORREF(pal.bg));
        let full_r = RECT {
            left: 0,
            top: 0,
            right: cw,
            bottom: ch,
        };
        let _ = FillRect(hdc, &full_r, bg_brush);
        let _ = DeleteObject(bg_brush);
    }

    if let Some(logo_bm) = get_cached_logo_100() {
        let logo_x = (cw - 100) / 2;
        let logo_y = 20;
        draw_hbitmap_alpha(hdc, logo_bm, logo_x, logo_y, 100, 100);
    }

    let cards = [
        RECT { left: 16, top: 136, right: 352, bottom: 204 },
        RECT { left: 16, top: 212, right: 352, bottom: 342 },
        RECT { left: 16, top: 350, right: 352, bottom: 482 },
        RECT { left: 16, top: 490, right: 352, bottom: 568 },
    ];
    for card in cards {
        draw_rounded_box(hdc, card, 12, None, pal.card_border);
    }

    let font_name = to_wide("Segoe UI");
    let hfont_title = CreateFontW(
        -14,
        0,
        0,
        0,
        FW_BOLD.0 as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
        PCWSTR(font_name.as_ptr()),
    );
    let hfont_body = CreateFontW(
        -14,
        0,
        0,
        0,
        FW_NORMAL.0 as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
        PCWSTR(font_name.as_ptr()),
    );

    let _ = SetBkMode(hdc, TRANSPARENT);

    let draw_lbl = |x: i32, y: i32, text: &str, col: u32, is_title: bool| {
        let old_f = SelectObject(hdc, if is_title { hfont_title } else { hfont_body });
        let _ = SetTextColor(hdc, COLORREF(col));
        let mut r = RECT {
            left: x,
            top: y,
            right: x + 220,
            bottom: y + 22,
        };
        let mut w_t: Vec<u16> = text.encode_utf16().collect();
        let _ = DrawTextW(
            hdc,
            &mut w_t,
            &mut r,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
        );
        let _ = SelectObject(hdc, old_f);
    };

    draw_lbl(28, 144, "Apariencia", pal.title_fg, true);
    draw_lbl(28, 172, "Tema de interfaz:", pal.fg, false);

    draw_lbl(28, 218, "Posición y Tamaño", pal.title_fg, true);
    draw_lbl(28, 244, "Posición:", pal.fg, false);
    draw_lbl(28, 276, "Tamaño de letra:", pal.fg, false);
    draw_lbl(28, 308, "Margen Lat:", pal.fg, false);
    draw_lbl(158, 308, "Sup:", pal.fg, false);
    draw_lbl(250, 308, "Inf:", pal.fg, false);

    let old_b = SelectObject(hdc, hfont_body);
    draw_selector_capsule(hdc, 210, 170, 130, 24, &cfg.theme, hover_key == 2, pal);
    draw_selector_capsule(hdc, 182, 242, 158, 24, &cfg.corner, hover_key == 3, pal);

    let active = get_active_field();
    draw_integrated_spin_capsule(
        hdc,
        282,
        275,
        58,
        24,
        cfg.font_size.clamp(10, 48),
        active == ActiveField::Font,
        win_pt.x,
        win_pt.y,
        pal,
    );
    draw_integrated_spin_capsule(
        hdc,
        104,
        307,
        48,
        24,
        cfg.margin_x.clamp(0, 800),
        active == ActiveField::MarginX,
        win_pt.x,
        win_pt.y,
        pal,
    );
    draw_integrated_spin_capsule(
        hdc,
        192,
        307,
        48,
        24,
        cfg.margin_top.clamp(0, 800),
        active == ActiveField::MarginTop,
        win_pt.x,
        win_pt.y,
        pal,
    );
    draw_integrated_spin_capsule(
        hdc,
        282,
        307,
        58,
        24,
        cfg.margin_bottom.clamp(0, 800),
        active == ActiveField::MarginBot,
        win_pt.x,
        win_pt.y,
        pal,
    );

    draw_lbl(28, 356, "Datos Visibles", pal.title_fg, true);
    draw_checkbox_row(
        hdc,
        28,
        380,
        305,
        22,
        "Mostrar Temperatura CPU",
        cfg.show_cpu,
        pal,
    );
    draw_checkbox_row(
        hdc,
        28,
        404,
        305,
        22,
        "Mostrar Temperatura GPU",
        cfg.show_gpu,
        pal,
    );
    draw_checkbox_row(hdc, 28, 428, 305, 22, "Mostrar FPS", cfg.show_fps, pal);
    draw_checkbox_row(
        hdc,
        28,
        452,
        305,
        22,
        "Mostrar Batería (Notebook)",
        cfg.show_bat,
        pal,
    );

    draw_lbl(28, 494, "Sistema", pal.title_fg, true);
    draw_checkbox_row(
        hdc,
        28,
        516,
        305,
        22,
        "Iniciar automáticamente con Windows",
        cfg.autostart,
        pal,
    );
    draw_checkbox_row(
        hdc,
        28,
        540,
        305,
        22,
        "Iniciar minimizado en la bandeja",
        cfg.start_minimized,
        pal,
    );
    let _ = SelectObject(hdc, old_b);

    let hfont_btn = CreateFontW(
        -13,
        0,
        0,
        0,
        FW_BOLD.0 as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
        PCWSTR(font_name.as_ptr()),
    );
    let old_btn_f = SelectObject(hdc, hfont_btn);
    let rst_r = RECT { left: 16, top: 578, right: 178, bottom: 614 };
    let min_r = RECT { left: 184, top: 578, right: 352, bottom: 614 };
    draw_transparent_action_button(
        hdc,
        hwnd,
        rst_r,
        "Reset config",
        false,
        BTN_RST_HOVER.load(Ordering::Relaxed),
        pal,
    );
    draw_transparent_action_button(
        hdc,
        hwnd,
        min_r,
        "Minimizar a la bandeja",
        false,
        BTN_MIN_HOVER.load(Ordering::Relaxed),
        pal,
    );
    let _ = SelectObject(hdc, old_btn_f);
    let _ = DeleteObject(hfont_btn);

    let _ = DeleteObject(hfont_title);
    let _ = DeleteObject(hfont_body);
}

unsafe extern "system" fn settings_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let cfg = get_config();
    let pal = get_palette(&cfg.theme);

    match msg {
        WM_CREATE => {
            APPLYING_UI.store(true, Ordering::Relaxed);
            set_active_field(ActiveField::None);
            LAST_HOVER_KEY.store(0, Ordering::Relaxed);
            apply_window_theme(hwnd, &pal);

            let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
            let font_name = to_wide("Segoe UI");
            let hfont_bold = CreateFontW(
                -13,
                0,
                0,
                0,
                FW_BOLD.0 as i32,
                0,
                0,
                0,
                DEFAULT_CHARSET.0 as u32,
                OUT_DEFAULT_PRECIS.0 as u32,
                CLIP_DEFAULT_PRECIS.0 as u32,
                CLEARTYPE_QUALITY.0 as u32,
                (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
                PCWSTR(font_name.as_ptr()),
            );

            let btn_rst = CreateWindowExW(
                Default::default(),
                PCWSTR(to_wide("BUTTON").as_ptr()),
                PCWSTR(to_wide("Reset config").as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | (BS_OWNERDRAW as u32) | WS_TABSTOP.0),
                16,
                578,
                162,
                36,
                hwnd,
                HMENU(ID_BTN_RESET as isize as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            let _ = SendMessageW(btn_rst, WM_SETFONT, WPARAM(hfont_bold.0 as usize), LPARAM(1));

            let btn = CreateWindowExW(
                Default::default(),
                PCWSTR(to_wide("BUTTON").as_ptr()),
                PCWSTR(to_wide("Minimizar a la bandeja").as_ptr()),
                WINDOW_STYLE(WS_CHILD.0 | WS_VISIBLE.0 | (BS_OWNERDRAW as u32) | WS_TABSTOP.0),
                184,
                578,
                168,
                36,
                hwnd,
                HMENU(ID_BTN_MINIMIZE as isize as *mut _),
                hinst,
                None,
            )
            .unwrap_or_default();
            let _ = SendMessageW(btn, WM_SETFONT, WPARAM(hfont_bold.0 as usize), LPARAM(1));

            APPLYING_UI.store(false, Ordering::Relaxed);
            LRESULT(0)
        }
        WM_PAINT => {
            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            let cw = (client.right - client.left).max(1);
            let ch = (client.bottom - client.top).max(1);

            let mut cur_pt = POINT::default();
            let _ = GetCursorPos(&mut cur_pt);
            let mut win_pt = cur_pt;
            let _ = ScreenToClient(hwnd, &mut win_pt);
            let hover_key = compute_hover_key(win_pt.x, win_pt.y);

            let mem_dc = CreateCompatibleDC(hdc);
            if !mem_dc.is_invalid() {
                let mem_bm = CreateCompatibleBitmap(hdc, cw, ch);
                let old_bm = SelectObject(mem_dc, mem_bm);
                render_settings_scene(mem_dc, hwnd, cw, ch, &cfg, &pal, hover_key, win_pt);
                let _ = BitBlt(hdc, 0, 0, cw, ch, mem_dc, 0, 0, SRCCOPY);
                let _ = SelectObject(mem_dc, old_bm);
                let _ = DeleteObject(mem_bm);
                let _ = DeleteDC(mem_dc);
            } else {
                render_settings_scene(hdc, hwnd, cw, ch, &cfg, &pal, hover_key, win_pt);
            }

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_DRAWITEM => {
            let dis = &*(lparam.0 as *const DRAWITEMSTRUCT);
            let ctl_id = dis.CtlID as i32;
            let pressed = (dis.itemState.0 & ODS_SELECTED.0) != 0;
            if ctl_id == ID_BTN_MINIMIZE {
                let hovered = BTN_MIN_HOVER.load(Ordering::Relaxed);
                draw_transparent_action_button(
                    dis.hDC,
                    hwnd,
                    dis.rcItem,
                    "Minimizar a la bandeja",
                    pressed,
                    hovered,
                    &pal,
                );
            } else if ctl_id == ID_BTN_RESET {
                let hovered = BTN_RST_HOVER.load(Ordering::Relaxed);
                draw_transparent_action_button(
                    dis.hDC,
                    hwnd,
                    dis.rcItem,
                    "Reset config",
                    pressed,
                    hovered,
                    &pal,
                );
            }
            LRESULT(1)
        }
        WM_MOUSEMOVE => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;
            let key = compute_hover_key(x, y);
            let prev_key = LAST_HOVER_KEY.swap(key, Ordering::Relaxed);

            let in_btn = key == 1;
            let prev_btn = BTN_MIN_HOVER.swap(in_btn, Ordering::Relaxed);
            if prev_btn != in_btn {
                if let Ok(btn) = GetDlgItem(hwnd, ID_BTN_MINIMIZE) {
                    let _ = InvalidateRect(btn, None, false);
                }
            }

            let in_rst = key == 4;
            let prev_rst = BTN_RST_HOVER.swap(in_rst, Ordering::Relaxed);
            if prev_rst != in_rst {
                if let Ok(btn) = GetDlgItem(hwnd, ID_BTN_RESET) {
                    let _ = InvalidateRect(btn, None, false);
                }
            }

            if prev_key != key {
                let _ = InvalidateRect(hwnd, None, false);
            }

            if key != 0 {
                if let Ok(cur) = LoadCursorW(None, IDC_HAND) {
                    let _ = SetCursor(cur);
                }
            }

            let mut tme = TRACKMOUSEEVENT {
                cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                dwFlags: TME_LEAVE,
                hwndTrack: hwnd,
                dwHoverTime: 0,
            };
            let _ = TrackMouseEvent(&mut tme);
            LRESULT(0)
        }
        WM_MOUSELEAVE => {
            LAST_HOVER_KEY.store(0, Ordering::Relaxed);
            let b1 = BTN_MIN_HOVER.swap(false, Ordering::Relaxed);
            let b2 = BTN_RST_HOVER.swap(false, Ordering::Relaxed);
            if b1 {
                if let Ok(btn) = GetDlgItem(hwnd, ID_BTN_MINIMIZE) {
                    let _ = InvalidateRect(btn, None, false);
                }
            }
            if b2 {
                if let Ok(btn) = GetDlgItem(hwnd, ID_BTN_RESET) {
                    let _ = InvalidateRect(btn, None, false);
                }
            }
            let _ = InvalidateRect(hwnd, None, false);
            LRESULT(0)
        }
        WM_LBUTTONDOWN => {
            let x = (lparam.0 & 0xFFFF) as i16 as i32;
            let y = ((lparam.0 >> 16) & 0xFFFF) as i16 as i32;

            if x >= 210 && x <= 340 && y >= 170 && y <= 194 {
                open_dark_dropdown(hwnd, PopupKind::Theme, &THEMES_LIST, 210, 196, 130);
                return LRESULT(0);
            }

            if x >= 182 && x <= 340 && y >= 242 && y <= 266 {
                open_dark_dropdown(hwnd, PopupKind::Corner, &CORNERS, 182, 268, 158);
                return LRESULT(0);
            }

            struct SpinBoxSpec {
                field: ActiveField,
                x: i32,
                y: i32,
                w: i32,
                h: i32,
                min_v: i32,
                max_v: i32,
            }
            let boxes = [
                SpinBoxSpec { field: ActiveField::Font, x: 282, y: 275, w: 58, h: 24, min_v: 10, max_v: 48 },
                SpinBoxSpec { field: ActiveField::MarginX, x: 104, y: 307, w: 48, h: 24, min_v: 0, max_v: 800 },
                SpinBoxSpec { field: ActiveField::MarginTop, x: 192, y: 307, w: 48, h: 24, min_v: 0, max_v: 800 },
                SpinBoxSpec { field: ActiveField::MarginBot, x: 282, y: 307, w: 58, h: 24, min_v: 0, max_v: 800 },
            ];

            for sb in boxes {
                if x >= sb.x && x <= sb.x + sb.w && y >= sb.y && y <= sb.y + sb.h {
                    set_active_field(sb.field);
                    let spin_left = sb.x + sb.w - 18;
                    let mid_y = sb.y + (sb.h / 2);
                    if x >= spin_left {
                        let delta = if y < mid_y { 1 } else { -1 };
                        let mut cfg = get_config();
                        match sb.field {
                            ActiveField::Font => cfg.font_size = (cfg.font_size + delta).clamp(sb.min_v, sb.max_v),
                            ActiveField::MarginX => cfg.margin_x = (cfg.margin_x + delta).clamp(sb.min_v, sb.max_v),
                            ActiveField::MarginTop => cfg.margin_top = (cfg.margin_top + delta).clamp(sb.min_v, sb.max_v),
                            ActiveField::MarginBot => cfg.margin_bottom = (cfg.margin_bottom + delta).clamp(sb.min_v, sb.max_v),
                            ActiveField::None => {}
                        }
                        set_and_save_config(cfg);
                        apply_overlay_now();
                    }
                    let _ = InvalidateRect(hwnd, None, false);
                    return LRESULT(0);
                }
            }

            if get_active_field() != ActiveField::None {
                set_active_field(ActiveField::None);
                let _ = InvalidateRect(hwnd, None, false);
            }

            if x >= 26 && x <= 338 {
                let mut updated = get_config();
                let mut changed = false;
                let mut is_sys = false;

                if y >= 378 && y <= 402 {
                    updated.show_cpu = !updated.show_cpu;
                    changed = true;
                } else if y >= 402 && y <= 426 {
                    updated.show_gpu = !updated.show_gpu;
                    changed = true;
                } else if y >= 426 && y <= 450 {
                    updated.show_fps = !updated.show_fps;
                    changed = true;
                } else if y >= 450 && y <= 476 {
                    updated.show_bat = !updated.show_bat;
                    changed = true;
                } else if y >= 514 && y <= 538 {
                    updated.autostart = !updated.autostart;
                    changed = true;
                    is_sys = true;
                } else if y >= 538 && y <= 564 {
                    updated.start_minimized = !updated.start_minimized;
                    changed = true;
                    is_sys = true;
                }

                if changed {
                    if is_sys {
                        apply_autostart_task(updated.autostart, updated.start_minimized);
                    }
                    set_and_save_config(updated);
                    let _ = InvalidateRect(hwnd, None, false);
                    apply_overlay_now();
                }
            }
            LRESULT(0)
        }
        WM_KEYDOWN => {
            match wparam.0 as u16 {
                v if v == VK_UP.0 => {
                    adjust_active_field(hwnd, 1);
                    return LRESULT(0);
                }
                v if v == VK_DOWN.0 => {
                    adjust_active_field(hwnd, -1);
                    return LRESULT(0);
                }
                v if v == VK_BACK.0 => {
                    backspace_active_field(hwnd);
                    return LRESULT(0);
                }
                v if v == VK_DELETE.0 || v == VK_ESCAPE.0 || v == VK_RETURN.0 => {
                    set_active_field(ActiveField::None);
                    let _ = InvalidateRect(hwnd, None, false);
                    return LRESULT(0);
                }
                _ => {}
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_CHAR => {
            let ch = (wparam.0 as u8) as char;
            if ch.is_ascii_digit() {
                if let Some(d) = ch.to_digit(10) {
                    push_digit_to_active_field(hwnd, d as i32);
                    return LRESULT(0);
                }
            }
            DefWindowProcW(hwnd, msg, wparam, lparam)
        }
        WM_COMMAND => {
            let id = wparam.0 & 0xFFFF;
            let notif = ((wparam.0 >> 16) & 0xFFFF) as u32;
            let mut updated = get_config();
            let mut changed = false;
            let mut theme_changed = false;

            match id {
                CMD_THEME_DARK => {
                    updated.theme = "Oscuro".to_string();
                    changed = true;
                    theme_changed = true;
                }
                CMD_THEME_LIGHT => {
                    updated.theme = "Claro".to_string();
                    changed = true;
                    theme_changed = true;
                }
                CMD_POS_TL => {
                    updated.corner = "Arriba-Izquierda".to_string();
                    changed = true;
                }
                CMD_POS_TR => {
                    updated.corner = "Arriba-Derecha".to_string();
                    changed = true;
                }
                CMD_POS_BL => {
                    updated.corner = "Abajo-Izquierda".to_string();
                    changed = true;
                }
                CMD_POS_BR => {
                    updated.corner = "Abajo-Derecha".to_string();
                    changed = true;
                }
                _ if (id as i32) == ID_BTN_RESET && notif == BN_CLICKED => {
                    show_styled_reset_dialog(hwnd);
                    return LRESULT(0);
                }
                _ if (id as i32) == ID_BTN_MINIMIZE && notif == BN_CLICKED => {
                    let _ = ShowWindow(hwnd, SW_HIDE);
                }
                _ => {}
            }

            if changed {
                set_and_save_config(updated.clone());
                if theme_changed {
                    let p = get_palette(&updated.theme);
                    apply_window_theme(hwnd, &p);
                }
                let _ = InvalidateRect(hwnd, None, false);
                apply_overlay_now();
            }
            LRESULT(0)
        }
        WM_CLOSE => {
            show_styled_close_dialog(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            if let Ok(mut st) = settings_hwnd_store().lock() {
                *st = 0;
            }
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn open_settings_window() {
    unsafe {
        if let Ok(st) = settings_hwnd_store().lock() {
            if *st != 0 {
                let h = HWND(*st as *mut _);
                let _ = ShowWindow(h, SW_SHOW);
                let _ = SetForegroundWindow(h);
                return;
            }
        }

        let hinst: HINSTANCE = GetModuleHandleW(None).unwrap_or_default().into();
        let class_name = to_wide("SphereTempMonitorSettingsRS");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(settings_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hbrBackground: HBRUSH(null_mut()),
            ..Default::default()
        };
        RegisterClassW(&wc);

        let sw = GetSystemMetrics(SM_CXSCREEN);
        let sh = GetSystemMetrics(SM_CYSCREEN);
        let w = 384;
        let h = 668;
        let x = (sw - w) / 2;
        let y = ((sh - h) / 2).max(20);

        if let Ok(hwnd) = CreateWindowExW(
            Default::default(),
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("SphereTempMonitor").as_ptr()),
            WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX,
            x,
            y,
            w,
            h,
            None,
            None,
            hinst,
            None,
        ) {
            if let Ok(mut st) = settings_hwnd_store().lock() {
                *st = hwnd.0 as isize;
            }
            let _ = ShowWindow(hwnd, SW_SHOW);
            let _ = UpdateWindow(hwnd);
        }
    }
}

unsafe fn render_overlay_scene(
    hdc: HDC,
    client: RECT,
    cfg: &AppConfig,
    segs: &[ColoredSegment],
) {
    let bg_brush = CreateSolidBrush(COLORREF(TRANSPARENT_COLOR_KEY));
    let _ = FillRect(hdc, &client, bg_brush);
    let _ = DeleteObject(bg_brush);

    let font_sz = cfg.font_size.clamp(10, 48);
    let font_name = to_wide("Segoe UI");
    let hfont = CreateFontW(
        -(font_sz + 4),
        0,
        0,
        0,
        FW_BOLD.0 as i32,
        0,
        0,
        0,
        DEFAULT_CHARSET.0 as u32,
        OUT_DEFAULT_PRECIS.0 as u32,
        CLIP_DEFAULT_PRECIS.0 as u32,
        CLEARTYPE_QUALITY.0 as u32,
        (DEFAULT_PITCH.0 | FF_DONTCARE.0) as u32,
        PCWSTR(font_name.as_ptr()),
    );

    if !hfont.0.is_null() {
        let old_font = SelectObject(hdc, hfont);
        let _ = SetBkMode(hdc, TRANSPARENT);

        let offsets = [
            (-2, 0),
            (2, 0),
            (0, -2),
            (0, 2),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ];
        let step_x = (font_sz as f32 * 0.62).max(8.0) as i32;
        let mut cursor_x = 10;

        for seg in segs {
            let mut wide_seg: Vec<u16> = seg.text.encode_utf16().collect();
            let seg_w = ((seg.text.chars().count() as i32) * step_x) + 12;

            let _ = SetTextColor(hdc, COLORREF(0x000A0A0A));
            for (dx, dy) in offsets {
                let mut shadow_rect = RECT {
                    left: cursor_x + dx,
                    top: client.top + dy,
                    right: cursor_x + seg_w + dx,
                    bottom: client.bottom + dy,
                };
                let _ = DrawTextW(
                    hdc,
                    &mut wide_seg,
                    &mut shadow_rect,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
                );
            }

            let _ = SetTextColor(hdc, COLORREF(seg.bgr_color));
            let mut text_rect = RECT {
                left: cursor_x,
                top: client.top,
                right: cursor_x + seg_w,
                bottom: client.bottom,
            };
            let _ = DrawTextW(
                hdc,
                &mut wide_seg,
                &mut text_rect,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOCLIP,
            );

            cursor_x += seg_w;
        }

        let _ = SelectObject(hdc, old_font);
        let _ = DeleteObject(hfont);
    }
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CREATE => {
            add_tray_icon(hwnd);
            let _ = SetTimer(hwnd, TIMER_TICK_ID, 500, None);
            let _ = SetTimer(hwnd, TIMER_TOPMOST_ID, 250, None);
            LRESULT(0)
        }
        WM_ERASEBKGND => LRESULT(1),
        WM_TRAY_ICON => {
            if (lparam.0 as u32) == WM_RBUTTONUP {
                show_tray_menu(hwnd);
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            match wparam.0 & 0xFFFF {
                CMD_OPEN_SETTINGS => open_settings_window(),
                CMD_TOGGLE_OVERLAY => {
                    let next = !OVERLAY_VISIBLE.load(Ordering::Relaxed);
                    OVERLAY_VISIBLE.store(next, Ordering::Relaxed);
                    let _ = ShowWindow(hwnd, if next { SW_SHOWNOACTIVATE } else { SW_HIDE });
                    if next {
                        apply_overlay_now();
                    }
                }
                CMD_EXIT_APP => {
                    let _ = PostMessageW(hwnd, WM_CLOSE, WPARAM(0), LPARAM(0));
                }
                _ => {}
            }
            LRESULT(0)
        }
        WM_TIMER => {
            if !OVERLAY_VISIBLE.load(Ordering::Relaxed) {
                return LRESULT(0);
            }
            if wparam.0 == TIMER_TOPMOST_ID {
                keep_overlay_topmost(hwnd);
            } else {
                apply_overlay_now();
            }
            LRESULT(0)
        }
        WM_PAINT => {
            let cfg = get_config();
            let snap = current_sensor_state().lock().map(|g| g.clone()).unwrap_or_default();
            let segs = build_segments(&cfg, &snap);

            let mut client = RECT::default();
            let _ = GetClientRect(hwnd, &mut client);
            let cw = (client.right - client.left).max(1);
            let ch = (client.bottom - client.top).max(1);

            let mut ps = PAINTSTRUCT::default();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mem_dc = CreateCompatibleDC(hdc);
            if !mem_dc.is_invalid() {
                let mem_bm = CreateCompatibleBitmap(hdc, cw, ch);
                if !mem_bm.is_invalid() {
                    let old_bm = SelectObject(mem_dc, mem_bm);
                    render_overlay_scene(mem_dc, client, &cfg, &segs);
                    let _ = BitBlt(hdc, 0, 0, cw, ch, mem_dc, 0, 0, SRCCOPY);
                    let _ = SelectObject(mem_dc, old_bm);
                    let _ = DeleteObject(mem_bm);
                } else {
                    render_overlay_scene(hdc, client, &cfg, &segs);
                }
                let _ = DeleteDC(mem_dc);
            } else {
                render_overlay_scene(hdc, client, &cfg, &segs);
            }

            let _ = EndPaint(hwnd, &ps);
            LRESULT(0)
        }
        WM_CLOSE => {
            remove_tray_icon(hwnd);
            let _ = DestroyWindow(hwnd);
            LRESULT(0)
        }
        WM_DESTROY => {
            terminate_all_child_processes();
            remove_tray_icon(hwnd);
            let _ = KillTimer(hwnd, TIMER_TICK_ID);
            let _ = KillTimer(hwnd, TIMER_TOPMOST_ID);
            PostQuitMessage(0);
            LRESULT(0)
        }
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

fn main() {
    let _ = config_cache();
    log_debug("=== Iniciando SphereTempMonitorRUST ===");
    let state = current_sensor_state();
    spawn_sensor_loop(state.clone());
    spawn_fps_reader(state);

    let cfg = get_config();
    let initial_segs = build_segments(&cfg, &SensorState::default());
    let (x, y, w, h) = calculate_window_rect(&cfg, total_text_len(&initial_segs));

    unsafe {
        let hinstance = GetModuleHandleW(None).unwrap_or_default();
        let hinst: HINSTANCE = hinstance.into();
        let class_name = to_wide("SphereTempMonitorOverlayRS");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(window_proc),
            hInstance: hinst,
            lpszClassName: PCWSTR(class_name.as_ptr()),
            hbrBackground: HBRUSH(null_mut()),
            ..Default::default()
        };

        RegisterClassW(&wc);

        let ex_style = WS_EX_LAYERED
            | WS_EX_TRANSPARENT
            | WS_EX_TOPMOST
            | WS_EX_TOOLWINDOW
            | WS_EX_NOACTIVATE;

        let hwnd = CreateWindowExW(
            ex_style,
            PCWSTR(class_name.as_ptr()),
            PCWSTR(to_wide("SphereTempMonitor").as_ptr()),
            WS_POPUP,
            x,
            y,
            w,
            h,
            None,
            None,
            hinst,
            None,
        )
        .unwrap_or_default();

        if let Ok(mut ov) = overlay_hwnd_store().lock() {
            *ov = hwnd.0 as isize;
        }

        let _ = SetLayeredWindowAttributes(hwnd, COLORREF(TRANSPARENT_COLOR_KEY), 255, LWA_COLORKEY);
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
        let _ = UpdateWindow(hwnd);
        let _ = SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            x,
            y,
            w,
            h,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );

        let args: Vec<String> = env::args().collect();
        let start_min = args.iter().any(|a| a == "--minimized") && cfg.start_minimized;
        if !start_min {
            open_settings_window();
        }

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).into() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}