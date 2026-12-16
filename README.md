<div align="center">
   <img width="320" height="320" alt="logo" src="https://github.com/user-attachments/assets/bef64f17-394d-4048-a18c-d6e2fac729d3" />

<div align="center">
  <img src="logo.png" alt="SphereTempMonitor Logo" width="110" />
  <h1>SphereTempMonitor</h1>
  <p><strong>Monitor de rendimiento y temperaturas en tiempo real ultra ligero para Windows con overlay transparente, alertas térmicas y dos ediciones disponibles: Rust (nueva) y Python (original).</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011%20x64-0078D6?logo=windows&logoColor=white" alt="Windows 10/11" />
    <img src="https://img.shields.io/badge/v2-Rust%20Nativo-DEA584?logo=rust&logoColor=black" alt="Rust" />
    <img src="https://img.shields.io/badge/v1-Python%20Original-3776AB?logo=python&logoColor=white" alt="Python" />
    <img src="https://img.shields.io/badge/Licencia-MIT-7C3AED" alt="Licencia MIT" />
  </p>
</div>

---

## 📌 Resumen del proyecto

**SphereTempMonitor** comenzó como una aplicación en **Python** (`v1`) pensada para monitorear temperaturas y FPS en pantalla sin software pesado. Posteriormente fue **reescrita en Rust (`v2`)** con interfaz Win32 nativa, conservando el mismo diseño, controles y experiencia de uso, pero con menor peso, arranque más rápido y sin necesidad de intérprete de Python.

En la sección de **[Releases](https://github.com/TonySphere/SphereTempMonitor/releases)** puedes descargar **ambas versiones** (`Rust` o `Python`) según lo que prefieras para tu equipo.

---

## 🚀 Versiones disponibles en Releases

Elige la versión que mejor se adapte a tu PC (ambas son un único `.exe` portable con permisos de Administrador automáticos):

* **🦀 `SphereTempMonitorRUST.exe` (v2 — Nueva / Recomendada · ~16 MB):** Reescrita en **Rust + Win32 nativo**. Arranque instantáneo, menor consumo de RAM, recursos gráficos cargados 100% desde memoria, soporte **multi-GPU (NVIDIA, AMD Radeon e Intel)**, botón *Reset config* y cero archivos extra junto al `.exe` (requiere `.NET 8+` y `PawnIO`, ambos con instalación asistida).
* **🐍 `SphereTempMonitor.exe` (v1 — Original en Python · ~28 MB):** Escrita en **Python** (empaquetada con PyInstaller). Incluye soporte **multi-GPU (NVIDIA, AMD Radeon e Intel)** y guarda la configuración en un archivo `config.json` portable junto al ejecutable.

---

## ✨ Características compartidas (ambas versiones)

* **👻 Overlay transparente *Click-Through*:** Muestra tus métricas flotando siempre visibles (*Always on Top*) sobre juegos en pantalla completa sin bordes y sobre la barra de tareas. Los clics atraviesan el texto por completo para no interrumpir tus partidas.
* **📊 Métricas en tiempo real:**
  * **CPU:** Temperatura para procesadores **Intel** y **AMD Ryzen** (vía `LibreHardwareMonitorLib` + `PawnIO`).
  * **GPU:** Soporte multi-marca para tarjetas gráficas **NVIDIA, AMD Radeon e Intel** (priorizando GPU dedicada sobre integrada cuando hay ambas).
  * **FPS:** Medición real de fotogramas por segundo mediante **Intel PresentMon** (con filtrado de procesos del sistema y suavizado).
  * **Batería (Notebook):** Porcentaje nativo del sistema (`BAT`) con alerta crítica al llegar al **20%**.
* **🚦 Alertas térmicas inteligentes:** Cada temperatura cambia de color de forma independiente: blanco neutro (`< 80 °C`), naranja de precaución (`80 °C – 90 °C`) y rojo crítico (`> 90 °C`).
* **🎨 Tema Oscuro neón y Tema Claro:** Interfaz personalizable con selector de **4 esquinas**, tamaño de letra (`10–48`) y márgenes al píxel (`Lat`, `Sup`, `Inf`).
* **📥 Bandeja del sistema e inicio automático:** Minimiza a la bandeja junto al reloj de Windows y permite configurar arranque automático con privilegios elevados (con opción de iniciar minimizado).
* **🛡️ Permisos de Administrador (UAC):** Ambas versiones solicitan elevación automáticamente al abrir para acceder a sensores de hardware, PresentMon y tareas programadas.

---

## ⚔️ Comparativa detallada: Rust vs. Python

| Característica | 🦀 Versión Rust (`SphereTempMonitorRUST.exe`) — **v2 Nueva** | 🐍 Versión Python (`SphereTempMonitor.exe`) — **v1 Original** |
| :--- | :--- | :--- |
| **Tecnología** | Rust + Win32 API nativa (sin intérprete) | Python (`Overlay.pyw`) + Tkinter + Pillow + `pystray` (PyInstaller) |
| **Tamaño aproximado** | **~16 MB** (1 solo `.exe`, CRT estático) | **~28 MB** (1 solo `.exe` empaquetado con PyInstaller) |
| **Rendimiento y RAM** | Arranque instantáneo y consumo mínimo de recursos | Ligero, pero incluye el runtime de Python/Tkinter |
| **Lectura de CPU** | Helper continuo embebido en `.NET 8+` (`CpuTempReader.exe`) + `LibreHardwareMonitorLib` 0.9.6 + `PawnIO` | `pythonnet` (`clr`) + `LibreHardwareMonitorLib.dll` + `PawnIO` |
| **Lectura de GPU** | Multi-marca (**NVIDIA, AMD Radeon e Intel**): `NVML` nativo para NVIDIA + respaldo `LibreHardwareMonitorLib` 0.9.6 para AMD e Intel | Multi-marca (**NVIDIA, AMD Radeon e Intel**) vía `LibreHardwareMonitorLib` + `pynvml` |
| **Dónde guarda la config** | Registro de Windows (`HKCU\Software\SphereTempMonitor`) — **0 archivos extra** junto al `.exe` | Archivo `config.json` junto al ejecutable (config portable en carpeta/pendrive) |
| **Extras** | Botón **Reset config**, cierre limpio de subprocesos, carga de imágenes/ícono 100% desde memoria e instalador asistido de `PawnIO` y `.NET 8` | Independiente de `.NET 8` (usa .NET Framework integrado en Windows) |

---

## 📥 Descarga e instalación

1. Ve a la sección **[Releases](https://github.com/TonySphere/SphereTempMonitor/releases)**.
2. Descarga la edición que prefieras:
   * **`SphereTempMonitorRUST.exe`** → Edición **Rust** (nueva, recomendada).
   * **`SphereTempMonitor.exe`** → Edición **Python** (v1 original).
3. Ejecútalo con doble clic y acepta el aviso de **Administrador (UAC)** (si Windows SmartScreen muestra un aviso por ser una app independiente, haz clic en *Más información → Ejecutar de todas formas*).
4. *(Solo primera vez si faltan en tu PC)*: la app detecta automáticamente si falta **PawnIO** (y en la versión Rust también **.NET 8+ Runtime**) y te ofrece instalarlos con un clic.

---

## 🎮 Guía rápida de uso

| Acción | Cómo hacerlo |
| :--- | :--- |
| **Cambiar tema visual** | Selecciona **Oscuro** o **Claro** en el menú desplegable de *Apariencia*. |
| **Mover el overlay** | Elige una de las **4 esquinas** y ajusta los márgenes **Lat**, **Sup** e **Inf** en tiempo real. |
| **Elegir datos visibles** | Marca o desmarca **CPU**, **GPU**, **FPS** o **Batería (Notebook)** según lo que necesites ver. |
| **Restaurar valores de fábrica** | *(Versión Rust)* Pulsa **Reset config** para reiniciar toda la configuración por defecto. |
| **Minimizar para jugar** | Pulsa **Minimizar a la bandeja** o cierra la ventana y elige minimizar. |
| **Volver a configurar** | Haz clic derecho en el ícono de **SphereTempMonitor** en la bandeja del sistema → *Abrir SphereTempMonitor*. |
| **Arranque con Windows** | Activa **Iniciar automáticamente con Windows** y marca **Iniciar minimizado** para que no estorbe al encender el PC. |

---

## 🗂️ Estructura de archivos

### Versión Rust (`SphereTempMonitorRUST/`)
```text
SphereTempMonitorRUST/
├── Cargo.toml                        # Metadatos, dependencias (windows, nvml-wrapper, image, serde) y perfil release
├── build.rs                          # Embebe todos los assets, compila el ícono Win32 y enlaza el manifiesto UAC
├── app.manifest                      # Manifiesto Windows con requireAdministrator (UAC)
├── .cargo/
│   └── config.toml                   # Compilación con CRT estático (+crt-static) en x86_64-pc-windows-msvc
├── src/
│   └── main.rs                       # App principal en Rust (UI Win32, overlay, tray, NVML, PresentMon y gestor de helpers)
├── cpu_helper/
│   ├── CpuTempReader.csproj          # Proyecto C# (.NET 8 single-file) con LibreHardwareMonitorLib 0.9.6
│   └── Program.cs                    # Servicio liviano de lectura continua de CPU y GPU multi-marca (NVIDIA, AMD e Intel)
├── assets/
│   ├── logo.png                      # Logo principal (embebido en memoria)
│   ├── fondo_negro_morado.png        # Fondo tema oscuro (embebido en memoria)
│   ├── fondo_blanco_morado.png       # Fondo tema claro (embebido en memoria)
│   ├── Icono.ico                     # Ícono de ejecutable, ventana y bandeja
│   ├── PresentMon.exe                # Intel PresentMon embebido para FPS
│   ├── PawnIO_setup.exe              # Instalador embebido de PawnIO
│   └── CpuTempReader.exe             # Helper compilado desde cpu_helper/
└── dist/
    └── SphereTempMonitorRUST.exe     # Ejecutable final único autocontenido
```

### Versión Python (`TempMonitor/` — v1 Original)
```text
TempMonitor/
├── Overlay.pyw                       # Código fuente principal en Python (Tkinter, overlay, bandeja y sensores)
├── SphereTempMonitor.spec            # Configuración de PyInstaller para generar el .exe único con UAC
├── convertir_icono.py                # Script auxiliar para generación del ícono .ico
├── Iniciar_Monitor.vbs               # Lanzador silencioso opcional para ejecutar sin consola
├── config.json                       # Configuración local portable generada al usar la app
├── logo.png / Fondo.png / dark.png / light.png / icono.ico   # Recursos gráficos
├── LibreHardwareMonitorLib.dll / HidSharp.dll / DiskInfoToolkit.dll  # Librerías de hardware
├── PresentMon.exe / PawnIO_setup.exe # Herramientas de FPS y driver PawnIO
└── SphereTempMonitor.exe             # Ejecutable final empaquetado con PyInstaller
```

---

## 🛠️ Cómo compilar desde cero

### Compilar Versión Rust
**Requisitos:** Rust (`x86_64-pc-windows-msvc`), Visual Studio Build Tools / Windows SDK (`rc.exe`, `link.exe`) y `.NET 8 SDK`.

```powershell
# 1. Compilar el helper de CPU en modo archivo único (.NET 8)
dotnet publish .\cpu_helper\CpuTempReader.csproj -c Release -o .\cpu_helper\publish
Copy-Item .\cpu_helper\publish\CpuTempReader.exe .\assets\CpuTempReader.exe -Force

# 2. Compilar el ejecutable único en Rust (Release)
cargo build --release
```
El binario final queda en `target\release\SphereTempMonitorRUST.exe` (sin dependencias externas).

### Compilar Versión Python (v1)
**Requisitos:** Python 3.x, `pyinstaller`, `pillow`, `pystray`, `pythonnet`, `nvidia-ml-py` (`pynvml`).

```powershell
pyinstaller SphereTempMonitor.spec
```
El binario final queda en `dist\SphereTempMonitor.exe`.

---

## ⚖️ Créditos y licencias de terceros

Este proyecto integra componentes de código abierto para la lectura de sensores y métricas de rendimiento:

* **[LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) (`LibreHardwareMonitorLib`):** Lectura de sensores térmicos de hardware. Distribuido bajo licencia **Mozilla Public License 2.0 (MPL-2.0)**.
* **[PawnIO](https://github.com/namazso/PawnIO.Releases):** Driver firmado utilizado por LibreHardwareMonitor para acceder de forma segura a los sensores de CPU en Windows.
* **[Intel PresentMon](https://github.com/GameTechDev/PresentMon) (`PresentMon.exe`):** Medición de tiempos de fotograma y cálculo de FPS. Copyright © Intel Corporation, licencia **MIT**.
* **NVML (`nvml-wrapper` / `pynvml`):** Interfaz oficial de monitoreo para GPUs NVIDIA.

---

<div align="center">
  <p>Desarrollado por <strong>TonySphere</strong></p>
</div>
