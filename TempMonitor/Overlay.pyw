import sys
import os
import json
import ctypes
import subprocess
import threading
import time
import gc
import winreg
import tkinter as tk
from tkinter import ttk, messagebox

try:
    from PIL import Image, ImageTk
    HAS_PIL = True
except Exception:
    HAS_PIL = False

if getattr(sys, "frozen", False):
    BASE_DIR = os.path.dirname(os.path.abspath(sys.executable))
    RESOURCE_DIR = getattr(sys, "_MEIPASS", BASE_DIR)
else:
    BASE_DIR = os.path.dirname(os.path.abspath(__file__))
    RESOURCE_DIR = BASE_DIR

os.chdir(BASE_DIR)

APP_NAME = "SphereTempMonitor"
CONFIG_FILE = os.path.join(BASE_DIR, "config.json")
DEFAULT_CONFIG = dict(
    theme="Oscuro",
    corner="Arriba-Izquierda",
    show_cpu=True,
    show_gpu=True,
    show_fps=True,
    show_bat=False,
    autostart=False,
    start_minimized=False,
    font_size=14,
    margin_x=12,
    margin_top=12,
    margin_bottom=4
)

COLOR_NORMAL = "#EBEEF2"
COLOR_WARM = "#FF9800"
COLOR_HOT = "#FF3B30"
TRANSPARENT_KEY = "#010101"

THEMES = dict(
    Claro=dict(
        bg="#F3F3F3",
        card_bg="#FFFFFF",
        fg="#1A1A1A",
        title_fg="#0067C0",
        accent="#0067C0",
        accent_hover="#00539C",
        btn_bg="#E5E5E5",
        btn_active="#D4D4D4",
        border="#D4D4D4",
        entry_bg="#FFFFFF"
    ),
    Oscuro=dict(
        bg="#0F0A1C",
        card_bg="#0F0A1C",
        fg="#F4F0FF",
        title_fg="#C084FC",
        accent="#7C3AED",
        accent_hover="#6D28D9",
        btn_bg="#24193E",
        btn_active="#322354",
        border="#0F0A1C",
        entry_bg="#1B1330"
    )
)

class SYSTEM_POWER_STATUS(ctypes.Structure):
    _fields_ = (
        ("ACLineStatus", ctypes.c_byte),
        ("BatteryFlag", ctypes.c_byte),
        ("BatteryLifePercent", ctypes.c_byte),
        ("SystemStatusFlag", ctypes.c_byte),
        ("BatteryLifeTime", ctypes.c_ulong),
        ("BatteryFullLifeTime", ctypes.c_ulong),
    )

def get_battery_percent():
    try:
        status = SYSTEM_POWER_STATUS()
        if ctypes.windll.kernel32.GetSystemPowerStatus(ctypes.byref(status)):
            if (status.BatteryFlag & 128) or status.BatteryLifePercent > 100:
                return -1
            return int(status.BatteryLifePercent)
    except Exception:
        pass
    return -1

def get_asset(filename):
    for folder in (BASE_DIR, RESOURCE_DIR):
        p = os.path.join(folder, filename)
        if os.path.exists(p):
            return p
    return None

def is_pawnio_installed():
    try:
        key = winreg.OpenKey(winreg.HKEY_LOCAL_MACHINE, r"SYSTEM\CurrentControlSet\Services\PawnIO")
        winreg.CloseKey(key)
        return True
    except Exception:
        return False

def check_and_install_pawnio():
    if is_pawnio_installed():
        return
    installer = get_asset("PawnIO_setup.exe")
    if not installer:
        return
    root_tmp = tk.Tk()
    root_tmp.withdraw()
    ico = get_asset("icono.ico")
    if ico:
        try:
            root_tmp.iconbitmap(ico)
        except Exception:
            pass
    answer = messagebox.askyesno(
        f"{APP_NAME} - Controlador de Sensores",
        "Para leer la temperatura real de tu procesador (CPU) en Windows 10/11 se necesita el controlador firmado PawnIO.\n\n"
        "¿Deseas instalarlo ahora automáticamente?",
        parent=root_tmp
    )
    root_tmp.destroy()
    if answer:
        try:
            subprocess.run((installer, "-install", "-silent"), check=False)
            if not is_pawnio_installed():
                subprocess.run((installer,), check=False)
        except Exception:
            pass

def ensure_single_instance():
    mutex = ctypes.windll.kernel32.CreateMutexW(None, False, "Global\\SphereTempMonitorMutex")
    if ctypes.windll.kernel32.GetLastError() == 183:
        return None
    return mutex

def get_temp_color(temp):
    if temp > 90:
        return COLOR_HOT
    if temp >= 80:
        return COLOR_WARM
    return COLOR_NORMAL

class HardwareMonitor:
    def __init__(self):
        self.cpu_temp = 0
        self.gpu_temp = 0
        self.fps = 0
        self.has_dedicated_gpu = False
        self.running = True
        self._lhm_computer = None
        self._nvml_handles = []
        self._wmi_service = None
        threading.Thread(target=self._sensor_loop, daemon=True).start()
        self._start_fps_reader()

    def _init_lhm(self):
        dll_path = get_asset("LibreHardwareMonitorLib.dll")
        if not dll_path:
            return
        try:
            import clr
            clr.AddReference(dll_path)
            from LibreHardwareMonitor.Hardware import Computer
            self._lhm_computer = Computer()
            self._lhm_computer.IsCpuEnabled = True
            self._lhm_computer.IsGpuEnabled = True
            self._lhm_computer.Open()
        except Exception:
            self._lhm_computer = None

    def _init_nvml(self):
        try:
            import pynvml
            pynvml.nvmlInit()
            count = pynvml.nvmlDeviceGetCount()
            handles = []
            for idx in range(count):
                try:
                    handles.append(pynvml.nvmlDeviceGetHandleByIndex(idx))
                except Exception:
                    pass
            self._nvml_handles = handles
        except Exception:
            self._nvml_handles = []

    def _init_wmi_com(self):
        try:
            import pythoncom
            import win32com.client
            pythoncom.CoInitialize()
            locator = win32com.client.Dispatch("WbemScripting.SWbemLocator")
            self._wmi_service = locator.ConnectServer(".", "root\\WMI")
        except Exception:
            self._wmi_service = None

    def _read_acpi_com(self):
        if not self._wmi_service:
            return 0
        try:
            zones = self._wmi_service.ExecQuery("SELECT CurrentTemperature FROM MSAcpi_ThermalZoneTemperature")
            for zone in zones:
                celsius = int(round((int(zone.CurrentTemperature) / 10.0) - 273.15))
                if 15 < celsius < 115:
                    return celsius
        except Exception:
            pass
        return 0

    def _read_acpi_ps(self):
        try:
            si = subprocess.STARTUPINFO()
            si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
            cmd = (
                "powershell", "-NoProfile", "-Command",
                "(Get-CimInstance -Namespace root/WMI -ClassName MSAcpi_ThermalZoneTemperature -ErrorAction SilentlyContinue | Select-Object -First 1).CurrentTemperature"
            )
            out = subprocess.check_output(cmd, startupinfo=si, stderr=subprocess.DEVNULL, timeout=1.2).decode().strip()
            if out.isdigit():
                celsius = int(round((int(out) / 10.0) - 273.15))
                if 15 < celsius < 115:
                    return celsius
        except Exception:
            pass
        return 0

    def _is_dedicated_gpu_name(self, name):
        n = (name or "").lower()
        integrated_keys = ("uhd graphics", "iris", "hd graphics", "radeon(tm) graphics", "vega", "microsoft basic", "basic display")
        if any(k in n for k in integrated_keys):
            return False
        return True

    def _collect_temp_sensors(self, hw, SensorType):
        sensors = []
        try:
            for s in hw.Sensors:
                if s.SensorType == SensorType.Temperature and s.Value is not None:
                    val = float(s.Value)
                    if 10 < val < 125:
                        sensors.append((str(s.Name).lower(), val))
        except Exception:
            pass

        try:
            for sub in hw.SubHardware:
                try:
                    sub.Update()
                except Exception:
                    pass
                for s in sub.Sensors:
                    if s.SensorType == SensorType.Temperature and s.Value is not None:
                        val = float(s.Value)
                        if 10 < val < 125:
                            sensors.append((str(s.Name).lower(), val))
        except Exception:
            pass

        return sensors

    def _start_fps_reader(self):
        pm_path = get_asset("PresentMon.exe")
        if not pm_path:
            return

        def get_foreground_pid():
            try:
                hwnd = ctypes.windll.user32.GetForegroundWindow()
                if hwnd:
                    pid = ctypes.c_ulong()
                    ctypes.windll.user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
                    return int(pid.value)
            except Exception:
                pass
            return 0

        def read_presentmon():
            my_pid = os.getpid()
            frame_count = 0
            window_start = time.time()
            last_valid_frame = time.time()

            def watchdog():
                while self.running:
                    if time.time() - last_valid_frame > 2.0:
                        self.fps = 0
                    time.sleep(0.5)

            threading.Thread(target=watchdog, daemon=True).start()

            arg_sets = (
                (pm_path, "--output_stdout", "--stop_existing_session", "--no_top"),
                (pm_path, "-output_stdout", "-stop_existing_session")
            )

            for cmd_args in arg_sets:
                if not self.running:
                    break
                try:
                    si = subprocess.STARTUPINFO()
                    si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
                    proc = subprocess.Popen(
                        cmd_args,
                        stdout=subprocess.PIPE,
                        stderr=subprocess.DEVNULL,
                        text=True,
                        bufsize=1,
                        startupinfo=si
                    )
                    pid_idx = -1
                    app_idx = -1
                    ms_idx = -1
                    got_header = False

                    for line in proc.stdout:
                        if not self.running:
                            proc.terminate()
                            return

                        parts = [p.strip() for p in line.strip().split(",")]
                        if ms_idx == -1:
                            for i, col in enumerate(parts):
                                cl = col.lower()
                                if cl in ("processid", "pid"):
                                    pid_idx = i
                                elif cl in ("application", "processname"):
                                    app_idx = i
                                elif "msbetweenpresents" in cl or "frametime" in cl:
                                    ms_idx = i
                            if ms_idx != -1:
                                got_header = True
                            continue

                        if len(parts) <= ms_idx:
                            continue

                        if app_idx != -1 and len(parts) > app_idx:
                            app_name = parts[app_idx].lower()
                            if "dwm.exe" in app_name or "spheretempmonitor" in app_name or "explorer.exe" in app_name:
                                continue

                        if pid_idx != -1 and len(parts) > pid_idx:
                            try:
                                row_pid = int(parts[pid_idx])
                                fg_pid = get_foreground_pid()
                                if row_pid == my_pid or (fg_pid > 0 and row_pid != fg_pid):
                                    continue
                            except ValueError:
                                pass

                        try:
                            ms = float(parts[ms_idx])
                            if ms >= 1.5:
                                frame_count += 1
                                now = time.time()
                                last_valid_frame = now
                                elapsed = now - window_start
                                if elapsed >= 0.5:
                                    self.fps = int(round(frame_count / elapsed))
                                    frame_count = 0
                                    window_start = now
                        except ValueError:
                            pass

                    proc.wait(timeout=1.0)
                    if got_header:
                        break
                except Exception:
                    pass

        threading.Thread(target=read_presentmon, daemon=True).start()

    def _sensor_loop(self):
        self._init_lhm()
        self._init_nvml()
        self._init_wmi_com()
        gc.collect()

        while self.running:
            found_cpu = 0
            found_gpu = 0
            fallback_gpu = 0
            dedicated_active = False

            if self._nvml_handles:
                try:
                    import pynvml
                    for h in self._nvml_handles:
                        try:
                            t_nv = int(pynvml.nvmlDeviceGetTemperature(h, pynvml.NVML_TEMPERATURE_GPU))
                            if 10 < t_nv < 125:
                                found_gpu = t_nv
                                dedicated_active = True
                                break
                        except Exception:
                            pass
                except Exception:
                    self._nvml_handles = []
            else:
                self._init_nvml()

            if self._lhm_computer:
                try:
                    from LibreHardwareMonitor.Hardware import HardwareType, SensorType
                    gpu_types = (HardwareType.GpuNvidia, HardwareType.GpuAmd, HardwareType.GpuIntel)
                    for hw in self._lhm_computer.Hardware:
                        hw.Update()
                        hw_type_str = str(hw.HardwareType).lower()
                        if hw.HardwareType == HardwareType.Cpu or "cpu" in hw_type_str:
                            core_max = None
                            pkg = None
                            temps = list()
                            for sname, val in self._collect_temp_sensors(hw, SensorType):
                                if val < 120:
                                    temps.append(val)
                                    if "core max" in sname:
                                        core_max = val
                                    elif "package" in sname or "tctl" in sname:
                                        pkg = val
                            if core_max is not None:
                                found_cpu = int(round(core_max))
                            elif pkg is not None:
                                found_cpu = int(round(pkg))
                            elif temps:
                                found_cpu = int(round(max(temps)))

                        elif hw.HardwareType in gpu_types or "gpu" in hw_type_str:
                            core_temp = None
                            gpu_temps = list()
                            for sname, val in self._collect_temp_sensors(hw, SensorType):
                                gpu_temps.append(val)
                                if any(k in sname for k in ("core", "edge", "gpu", "hot spot", "hotspot")):
                                    core_temp = val
                            t_val = int(round(core_temp)) if core_temp is not None else (int(round(max(gpu_temps))) if gpu_temps else 0)
                            if t_val > 0:
                                if self._is_dedicated_gpu_name(str(hw.Name)) or hw.HardwareType in (HardwareType.GpuNvidia, HardwareType.GpuAmd):
                                    dedicated_active = True
                                    if found_gpu == 0:
                                        found_gpu = t_val
                                elif fallback_gpu == 0:
                                    fallback_gpu = t_val
                except Exception:
                    pass

            if found_gpu == 0 and fallback_gpu > 0:
                found_gpu = fallback_gpu

            if found_cpu == 0:
                found_cpu = self._read_acpi_com()
            if found_cpu == 0:
                found_cpu = self._read_acpi_ps()

            if found_cpu > 0:
                self.cpu_temp = found_cpu

            self.has_dedicated_gpu = dedicated_active or bool(self._nvml_handles) or (found_gpu > 0)
            if found_gpu > 0:
                self.gpu_temp = found_gpu

            time.sleep(1.0)

        if self._lhm_computer:
            try:
                self._lhm_computer.Close()
            except Exception:
                pass

class OverlayWindow(tk.Toplevel):
    def __init__(self, master, config):
        super().__init__(master)
        self.config_data = config
        self.last_signature = None
        self.overrideredirect(True)
        self.attributes("-topmost", True)
        self.attributes("-transparentcolor", TRANSPARENT_KEY)
        self.configure(bg=TRANSPARENT_KEY)
        self.canvas = tk.Canvas(self, bg=TRANSPARENT_KEY, highlightthickness=0, bd=0)
        self.canvas.pack(fill=tk.BOTH, expand=True)
        self.update_idletasks()
        self._apply_win32_clickthrough()

    def _apply_win32_clickthrough(self):
        try:
            hwnd = ctypes.windll.user32.GetParent(self.winfo_id()) or self.winfo_id()
            GWL_EXSTYLE = -20
            flags = 0x00080000 | 0x00000020 | 0x08000000 | 0x00000008 | 0x00000080
            style = ctypes.windll.user32.GetWindowLongW(hwnd, GWL_EXSTYLE)
            ctypes.windll.user32.SetWindowLongW(hwnd, GWL_EXSTYLE, style | flags)
            self._hwnd = hwnd
            self.force_topmost()
        except Exception:
            self._hwnd = self.winfo_id()

    def force_topmost(self):
        try:
            self.attributes("-topmost", True)
            self.lift()
            user32 = ctypes.windll.user32
            user32.SetWindowPos(self._hwnd, -1, 0, 0, 0, 0, 0x0002 | 0x0001 | 0x0010 | 0x0040)
            user32.BringWindowToTop(self._hwnd)
        except Exception:
            pass

    def render_segments(self, segments, force=False):
        font_sz = self.config_data.get("font_size", 14)
        corner = self.config_data.get("corner", "Arriba-Izquierda")
        mx = self.config_data.get("margin_x", 12)
        mt = self.config_data.get("margin_top", 12)
        mb = self.config_data.get("margin_bottom", 4)

        sig = (tuple(segments), font_sz, corner, mx, mt, mb)
        if not force and sig == self.last_signature:
            self.force_topmost()
            return
        self.last_signature = sig
        self.canvas.delete("all")
        if not segments:
            self.geometry("1x1+0+0")
            return

        font_spec = ("Segoe UI", font_sz, "bold")
        x_cursor = 8
        y_center = font_sz + 6
        shadows = (
            (-2, 0, "#0A0A0A"), (2, 0, "#0A0A0A"), (0, -2, "#0A0A0A"), (0, 2, "#0A0A0A"),
            (-1, -1, "#050505"), (1, -1, "#050505"), (-1, 1, "#050505"), (1, 1, "#050505"),
            (0, 3, "#121212")
        )
        for text, color in segments:
            if not text:
                continue
            for dx, dy, scolor in shadows:
                self.canvas.create_text(x_cursor + dx, y_center + dy, text=text, font=font_spec, fill=scolor, anchor="w")
            item_id = self.canvas.create_text(x_cursor, y_center, text=text, font=font_spec, fill=color, anchor="w")
            bbox = self.canvas.bbox(item_id)
            if bbox:
                x_cursor = bbox[2]

        total_w = int(x_cursor + 8)
        total_h = int((font_sz * 2) + 10)
        sw = self.winfo_screenwidth()
        sh = self.winfo_screenheight()

        if corner == "Arriba-Izquierda":
            x, y = int(mx), int(mt)
        elif corner == "Arriba-Derecha":
            x, y = int(sw - total_w - mx), int(mt)
        elif corner == "Abajo-Izquierda":
            x, y = int(mx), int(sh - total_h - mb)
        else:
            x, y = int(sw - total_w - mx), int(sh - total_h - mb)

        self.geometry(f"{total_w}x{total_h}+{x}+{y}")
        self.update_idletasks()
        try:
            ctypes.windll.user32.SetWindowPos(self._hwnd, -1, x, y, total_w, total_h, 0x0010 | 0x0040)
        except Exception:
            pass

class RoundedButton(tk.Canvas):
    def __init__(self, parent, text, width, height, radius, bg_color, hover_color, fg_color, parent_bg, command):
        super().__init__(parent, width=width, height=height, bg=parent_bg, highlightthickness=0, bd=0, cursor="hand2")
        self.text = text
        self.w = width
        self.h = height
        self.r = radius
        self.bg_color = bg_color
        self.hover_color = hover_color
        self.fg_color = fg_color
        self.command = command
        self._draw(self.bg_color)
        self.bind("<Enter>", lambda e: self._draw(self.hover_color))
        self.bind("<Leave>", lambda e: self._draw(self.bg_color))
        self.bind("<Button-1>", lambda e: self.command())

    def set_colors(self, bg_color, hover_color, parent_bg):
        self.bg_color = bg_color
        self.hover_color = hover_color
        self.configure(bg=parent_bg)
        self._draw(self.bg_color)

    def _draw(self, fill_col):
        self.delete("all")
        r = self.r
        w, h = self.w, self.h
        pts = (
            r, 0, w - r, 0, w, 0, w, r, w, h - r, w, h, w - r, h,
            r, h, 0, h, 0, h - r, 0, r, 0, 0
        )
        self.create_polygon(pts, smooth=True, fill=fill_col, outline="")
        self.create_text(w // 2, h // 2, text=self.text, fill=self.fg_color, font=("Segoe UI", 9, "bold"))

class CloseDialog(tk.Toplevel):
    def __init__(self, parent, theme_colors, is_dark=True):
        super().__init__(parent)
        self.result = "cancel"
        self.title(f"Cerrar {APP_NAME}")
        self.resizable(False, False)
        self.configure(bg=theme_colors.get("bg"))
        self.transient(parent)
        self.grab_set()
        ico = get_asset("icono.ico")
        if ico:
            try:
                self.iconbitmap(ico)
            except Exception:
                pass
        w, h = 420, 132
        px = parent.winfo_x() + (parent.winfo_width() // 2) - (w // 2)
        py = parent.winfo_y() + (parent.winfo_height() // 2) - (h // 2)
        self.geometry(f"{w}x{h}+{px}+{py}")

        try:
            self.update_idletasks()
            hwnd = ctypes.windll.user32.GetParent(self.winfo_id()) or self.winfo_id()
            dark_val = ctypes.c_int(1 if is_dark else 0)
            ctypes.windll.dwmapi.DwmSetWindowAttribute(hwnd, 20, ctypes.byref(dark_val), ctypes.sizeof(dark_val))
        except Exception:
            pass

        tk.Label(
            self, text=f"¿Qué deseas hacer con {APP_NAME}?",
            bg=theme_colors.get("bg"), fg=theme_colors.get("fg"),
            font=("Segoe UI", 10, "bold")
        ).pack(pady=(20, 18))

        btn_min = RoundedButton(
            self, text="Minimizar a la bandeja", width=152, height=32, radius=14,
            bg_color=theme_colors.get("accent"), hover_color=theme_colors.get("accent_hover"),
            fg_color="#FFFFFF", parent_bg=theme_colors.get("bg"),
            command=lambda: self._choose("minimize")
        )
        btn_min.place(x=16, y=74)

        btn_exit = RoundedButton(
            self, text="Cerrar completamente", width=146, height=32, radius=14,
            bg_color="#D32F2F", hover_color="#B71C1C",
            fg_color="#FFFFFF", parent_bg=theme_colors.get("bg"),
            command=lambda: self._choose("exit")
        )
        btn_exit.place(x=176, y=74)

        btn_can = RoundedButton(
            self, text="Cancelar", width=74, height=32, radius=14,
            bg_color=theme_colors.get("btn_bg"), hover_color=theme_colors.get("btn_active"),
            fg_color=theme_colors.get("fg"), parent_bg=theme_colors.get("bg"),
            command=lambda: self._choose("cancel")
        )
        btn_can.place(x=330, y=74)

        self.protocol("WM_DELETE_WINDOW", lambda: self._choose("cancel"))
        self.wait_window(self)

    def _choose(self, action):
        self.result = action
        self.destroy()

class TrayIconWin32:
    def __init__(self, tk_root, on_open, on_exit):
        self.root = tk_root
        self.on_open = on_open
        self.on_exit = on_exit
        self.icon = None
        threading.Thread(target=self._run_pystray, daemon=True).start()

    def _run_pystray(self):
        try:
            import pystray
            img = None
            for asset_name in ("icono.ico", "logo.png"):
                p = get_asset(asset_name)
                if p and HAS_PIL:
                    img = Image.open(p).convert("RGBA").resize((32, 32), Image.Resampling.LANCZOS)
                    break
            if img is None and HAS_PIL:
                img = Image.new("RGBA", (32, 32), "#7C3AED")

            menu = pystray.Menu(
                pystray.MenuItem(f"Abrir {APP_NAME}", self._handle_open, default=True),
                pystray.Menu.SEPARATOR,
                pystray.MenuItem("Cerrar completamente", self._handle_exit)
            )
            self.icon = pystray.Icon(APP_NAME, img, APP_NAME, menu)
            self.icon.run()
        except Exception:
            pass

    def _handle_open(self, icon=None, item=None):
        self.root.after(0, self.on_open)

    def _handle_exit(self, icon=None, item=None):
        self.root.after(0, self.on_exit)

    def remove(self):
        if self.icon:
            try:
                self.icon.stop()
            except Exception:
                pass

class ConfigApp(tk.Tk):
    def __init__(self):
        super().__init__()
        self.title(APP_NAME)
        self.resizable(False, False)
        self._is_first_run = not os.path.exists(CONFIG_FILE)
        self.config_data = self.load_config()
        self.style = ttk.Style(self)
        self.style.theme_use("clam")
        self.monitor = HardwareMonitor()
        self.overlay = OverlayWindow(self, self.config_data)
        self._bg_base = None
        self._img_refs = list()
        self._build_ui()
        self.apply_theme()
        self.tray = TrayIconWin32(self, self.restore_window, self.quit_app)
        self.protocol("WM_DELETE_WINDOW", self.on_close_prompt)
        self._sensor_tick()
        self._keep_top_loop()
        if "--minimized" in sys.argv:
            self.withdraw()

    def load_config(self):
        cfg = DEFAULT_CONFIG.copy()
        if os.path.exists(CONFIG_FILE):
            try:
                with open(CONFIG_FILE, "r", encoding="utf-8") as f:
                    cfg.update(json.load(f))
            except Exception:
                pass
        else:
            self.config_data = cfg
            self.save_config()
        return cfg

    def save_config(self):
        try:
            with open(CONFIG_FILE, "w", encoding="utf-8") as f:
                json.dump(self.config_data, f, indent=4)
        except Exception:
            pass

    def _is_autostart_enabled(self):
        try:
            si = subprocess.STARTUPINFO()
            si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
            res = subprocess.run(("schtasks", "/query", "/tn", APP_NAME), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, startupinfo=si)
            return res.returncode == 0
        except Exception:
            return False

    def _toggle_autostart(self):
        enabled = bool(self.var_autostart.get())
        min_flag = " --minimized" if self.var_minimized.get() else ""
        try:
            si = subprocess.STARTUPINFO()
            si.dwFlags |= subprocess.STARTF_USESHOWWINDOW
            if enabled:
                if getattr(sys, "frozen", False):
                    target = f'"{sys.executable}"{min_flag}'
                else:
                    vbs = os.path.join(BASE_DIR, "Iniciar_Monitor.vbs")
                    target = f'wscript.exe "{vbs}"' if os.path.exists(vbs) else f'pythonw.exe "{os.path.abspath(__file__)}"{min_flag}'
                subprocess.run(("schtasks", "/create", "/f", "/tn", APP_NAME, "/tr", target, "/sc", "onlogon", "/rl", "highest"), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, startupinfo=si)
            else:
                subprocess.run(("schtasks", "/delete", "/f", "/tn", APP_NAME), stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, startupinfo=si)
        except Exception:
            pass

    def _draw_text(self, x, y, text, font, color, tag=None):
        if self.config_data.get("theme", "Oscuro") == "Oscuro":
            self.bg_canvas.create_text(x + 1, y + 1, text=text, font=font, fill="#07040E", anchor="nw", tags=tag)
        self.bg_canvas.create_text(x, y, text=text, font=font, fill=color, anchor="nw", tags=tag)

    def _draw_checkbox(self, x, y, label_text, var, callback, tag_name):
        theme_name = self.config_data.get("theme", "Oscuro")
        c = THEMES.get(theme_name, THEMES.get("Oscuro"))
        is_dark = (theme_name == "Oscuro")
        checked = var.get()

        border_col = "#E9D5FF" if checked else ("#9F8FEF" if is_dark else "#8E8E93")
        fill_col = c.get("accent") if checked else ("#160F29" if is_dark else "#FFFFFF")

        self.bg_canvas.create_rectangle(
            x, y, x + 16, y + 16,
            fill=fill_col, outline=border_col, width=1.5, tags=tag_name
        )
        if checked:
            self.bg_canvas.create_line(
                x + 3.5, y + 8.5, x + 6.8, y + 12.0, x + 12.8, y + 4.5,
                fill="#FFFFFF", width=2.2, capstyle=tk.ROUND, joinstyle=tk.ROUND, tags=tag_name
            )

        self._draw_text(x + 25, y - 1, label_text, ("Segoe UI", 9), c.get("fg"), tag=tag_name)
        self.bg_canvas.create_rectangle(x - 2, y - 3, x + 290, y + 19, fill="", outline="", tags=tag_name)

        def on_click(event):
            var.set(not var.get())
            callback()

        self.bg_canvas.tag_bind(tag_name, "<Button-1>", on_click)

    def _build_ui(self):
        ico = get_asset("icono.ico")
        if ico:
            try:
                self.iconbitmap(ico)
            except Exception:
                pass

        self.win_w, self.win_h = 368, 540
        self.geometry(f"{self.win_w}x{self.win_h}")

        self.bg_canvas = tk.Canvas(self, width=self.win_w, height=self.win_h, highlightthickness=0, bd=0)
        self.bg_canvas.place(x=0, y=0)

        if HAS_PIL:
            for bg_name in ("fondo.png", "fondo.jpg"):
                bg_path = get_asset(bg_name)
                if bg_path:
                    try:
                        self._bg_base = Image.open(bg_path).convert("RGBA").resize((self.win_w, self.win_h), Image.Resampling.LANCZOS)
                    except Exception:
                        pass
                    break

        initial_autostart = False if self._is_first_run else bool(self.config_data.get("autostart", self._is_autostart_enabled()))

        self.var_theme = tk.StringVar(value=self.config_data.get("theme", "Oscuro"))
        self.var_corner = tk.StringVar(value=self.config_data.get("corner", "Arriba-Izquierda"))
        self.var_font = tk.IntVar(value=self.config_data.get("font_size", 14))
        self.var_mx = tk.IntVar(value=self.config_data.get("margin_x", 12))
        self.var_mtop = tk.IntVar(value=self.config_data.get("margin_top", 12))
        self.var_mbot = tk.IntVar(value=self.config_data.get("margin_bottom", 4))
        self.var_cpu = tk.BooleanVar(value=self.config_data.get("show_cpu", True))
        self.var_gpu = tk.BooleanVar(value=self.config_data.get("show_gpu", True))
        self.var_fps = tk.BooleanVar(value=self.config_data.get("show_fps", True))
        self.var_bat = tk.BooleanVar(value=self.config_data.get("show_bat", False))
        self.var_autostart = tk.BooleanVar(value=initial_autostart)
        self.var_minimized = tk.BooleanVar(value=self.config_data.get("start_minimized", False))

        cb_th = ttk.Combobox(self, textvariable=self.var_theme, state="readonly", width=16, values=("Oscuro", "Claro"))
        cb_th.place(x=214, y=108)
        cb_th.bind("<<ComboboxSelected>>", lambda e: self.on_change())

        cb_c = ttk.Combobox(self, textvariable=self.var_corner, state="readonly", width=16, values=("Arriba-Izquierda", "Arriba-Derecha", "Abajo-Izquierda", "Abajo-Derecha"))
        cb_c.place(x=214, y=179)
        cb_c.bind("<<ComboboxSelected>>", lambda e: self.on_change())

        sp_f = ttk.Spinbox(self, from_=10, to=48, textvariable=self.var_font, width=6, command=self.on_change)
        sp_f.place(x=278, y=209)
        sp_f.bind("<KeyRelease>", lambda e: self.on_change())

        sp_mx = ttk.Spinbox(self, from_=0, to=300, textvariable=self.var_mx, width=4, command=self.on_change)
        sp_mx.place(x=98, y=238)
        sp_mx.bind("<KeyRelease>", lambda e: self.on_change())

        sp_mt = ttk.Spinbox(self, from_=0, to=300, textvariable=self.var_mtop, width=4, command=self.on_change)
        sp_mt.place(x=196, y=238)
        sp_mt.bind("<KeyRelease>", lambda e: self.on_change())

        sp_mb = ttk.Spinbox(self, from_=0, to=300, textvariable=self.var_mbot, width=4, command=self.on_change)
        sp_mb.place(x=288, y=238)
        sp_mb.bind("<KeyRelease>", lambda e: self.on_change())

        self.btn_min = RoundedButton(
            self, text="Minimizar a la bandeja (Seguir jugando)",
            width=336, height=34, radius=16,
            bg_color="#7C3AED", hover_color="#6D28D9", fg_color="#FFFFFF",
            parent_bg="#0F0A1C", command=self.withdraw
        )
        self.btn_min.place(x=16, y=495)

    def apply_theme(self):
        theme_name = self.config_data.get("theme", "Oscuro")
        c = THEMES.get(theme_name, THEMES.get("Oscuro"))
        is_dark = (theme_name == "Oscuro")
        self.configure(bg=c.get("bg"))
        self.bg_canvas.configure(bg=c.get("bg"))
        self.bg_canvas.delete("all")
        self._img_refs.clear()

        if is_dark and HAS_PIL and self._bg_base:
            photo_main = ImageTk.PhotoImage(self._bg_base)
            self._img_refs.append(photo_main)
            self.bg_canvas.create_image(0, 0, image=photo_main, anchor="nw")
        else:
            for y1, y2 in ((78, 142), (150, 272), (280, 404), (410, 486)):
                self.bg_canvas.create_rectangle(16, y1, 352, y2, fill=c.get("card_bg"), outline=c.get("border"), width=1)

        logo_path = get_asset("logo.png")
        if HAS_PIL and logo_path:
            try:
                img_logo = Image.open(logo_path).convert("RGBA").resize((56, 56), Image.Resampling.LANCZOS)
                logo_photo = ImageTk.PhotoImage(img_logo)
                self._img_refs.append(logo_photo)
                self.bg_canvas.create_image(184, 40, image=logo_photo, anchor="center")
            except Exception:
                pass

        f_title = ("Segoe UI", 9, "bold")
        f_body = ("Segoe UI", 9)

        self._draw_text(28, 84, "Apariencia", f_title, c.get("title_fg"))
        self._draw_text(28, 110, "Tema de interfaz:", f_body, c.get("fg"))

        self._draw_text(28, 156, "Posición y Tamaño", f_title, c.get("title_fg"))
        self._draw_text(28, 181, "Esquina:", f_body, c.get("fg"))
        self._draw_text(28, 210, "Tamaño de letra:", f_body, c.get("fg"))
        self._draw_text(28, 239, "Margen Lat:", f_body, c.get("fg"))
        self._draw_text(162, 239, "Sup:", f_body, c.get("fg"))
        self._draw_text(260, 239, "Inf:", f_body, c.get("fg"))

        self._draw_text(28, 286, "Datos Visibles", f_title, c.get("title_fg"))
        self._draw_checkbox(28, 310, "Mostrar Temperatura CPU", self.var_cpu, self.on_change, "chk_cpu")
        self._draw_checkbox(28, 333, "Mostrar Temperatura GPU", self.var_gpu, self.on_change, "chk_gpu")
        self._draw_checkbox(28, 356, "Mostrar FPS", self.var_fps, self.on_change, "chk_fps")
        self._draw_checkbox(28, 379, "Mostrar Batería (Notebook)", self.var_bat, self.on_change, "chk_bat")

        self._draw_text(28, 416, "Sistema", f_title, c.get("title_fg"))
        self._draw_checkbox(28, 438, "Iniciar automáticamente con Windows", self.var_autostart, self._on_autostart_click, "chk_auto")
        self._draw_checkbox(28, 461, "Iniciar minimizado en la bandeja", self.var_minimized, self._on_autostart_click, "chk_min")

        self.btn_min.set_colors(c.get("accent"), c.get("accent_hover"), c.get("bg"))
        self.style.configure("TCombobox", fieldbackground=c.get("entry_bg"), background=c.get("btn_bg"), foreground=c.get("fg"), arrowcolor=c.get("fg"))
        self.style.map("TCombobox", fieldbackground=(("readonly", c.get("entry_bg")),), foreground=(("readonly", c.get("fg")),))
        self.style.configure("TSpinbox", fieldbackground=c.get("entry_bg"), background=c.get("btn_bg"), foreground=c.get("fg"), arrowcolor=c.get("fg"))

        try:
            self.update_idletasks()
            hwnd = ctypes.windll.user32.GetParent(self.winfo_id()) or self.winfo_id()
            dark_val = ctypes.c_int(1 if is_dark else 0)
            ctypes.windll.dwmapi.DwmSetWindowAttribute(hwnd, 20, ctypes.byref(dark_val), ctypes.sizeof(dark_val))
        except Exception:
            pass

    def _on_autostart_click(self):
        self._toggle_autostart()
        self.on_change()

    def on_change(self):
        try:
            self.config_data.update(dict(
                theme=self.var_theme.get(),
                corner=self.var_corner.get(),
                font_size=max(10, min(48, int(self.var_font.get()))),
                margin_x=max(0, int(self.var_mx.get())),
                margin_top=max(0, int(self.var_mtop.get())),
                margin_bottom=max(0, int(self.var_mbot.get())),
                show_cpu=bool(self.var_cpu.get()),
                show_gpu=bool(self.var_gpu.get()),
                show_fps=bool(self.var_fps.get()),
                show_bat=bool(self.var_bat.get()),
                autostart=bool(self.var_autostart.get()),
                start_minimized=bool(self.var_minimized.get())
            ))
            self.save_config()
            self.apply_theme()
            self._update_overlay(force=True)
        except Exception:
            pass

    def _update_overlay(self, force=False):
        items = list()
        if self.config_data.get("show_cpu", True):
            c = self.monitor.cpu_temp
            items.append((f"CPU: {c}°C" if c > 0 else "CPU: --°C", get_temp_color(c)))

        if self.config_data.get("show_gpu", True):
            g = self.monitor.gpu_temp
            items.append((f"GPU: {g}°C" if g > 0 else "GPU: --°C", get_temp_color(g)))

        if self.config_data.get("show_fps", True):
            f = self.monitor.fps
            items.append((f"{f} FPS" if f > 0 else "-- FPS", COLOR_NORMAL))

        if self.config_data.get("show_bat", False):
            b = get_battery_percent()
            if b >= 0:
                bat_col = COLOR_HOT if b <= 20 else COLOR_NORMAL
                items.append((f"BAT: {b}%", bat_col))
            else:
                items.append(("BAT: --%", COLOR_NORMAL))

        segments = list()
        for i, (txt, col) in enumerate(items):
            if i > 0:
                segments.append((" | ", COLOR_NORMAL))
            segments.append((txt, col))
        self.overlay.render_segments(segments, force=force)

    def _sensor_tick(self):
        self._update_overlay(force=False)
        self.after(1000, self._sensor_tick)

    def _keep_top_loop(self):
        self.overlay.force_topmost()
        self.after(250, self._keep_top_loop)

    def restore_window(self):
        self.deiconify()
        self.lift()

    def on_close_prompt(self):
        theme_name = self.config_data.get("theme", "Oscuro")
        theme_colors = THEMES.get(theme_name, THEMES.get("Oscuro"))
        dlg = CloseDialog(self, theme_colors, is_dark=(theme_name == "Oscuro"))
        if dlg.result == "minimize":
            self.withdraw()
        elif dlg.result == "exit":
            self.quit_app()

    def quit_app(self):
        self.monitor.running = False
        self.tray.remove()
        self.destroy()
        sys.exit(0)

if __name__ == "__main__":
    mutex = ensure_single_instance()
    if mutex is None:
        sys.exit(0)
    check_and_install_pawnio()
    app = ConfigApp()
    app.mainloop()