<div align="center">
   <img width="320" height="320" alt="logo" src="https://github.com/user-attachments/assets/bef64f17-394d-4048-a18c-d6e2fac729d3" />


# 🌡️ SphereTempMonitor

**SphereTempMonitor** es un monitor de hardware y rendimiento en tiempo real, ultra ligero y 100% portable para Windows 10 y Windows 11. 

Está diseñado como un *overlay* discreto y minimalista que muestra las temperaturas de tu **CPU** y **GPU**, los **FPS** en pantalla y el nivel de **batería** directamente sobre tus juegos o aplicaciones sin consumir recursos ni interrumpir tus clics.


## ✨ Características principales

* **👻 Overlay transparente *Click-Through*:** Muestra tus métricas flotando siempre visibles (*Always on Top*) sobre juegos en pantalla completa sin bordes y sobre la barra de tareas de Windows. Los clics atraviesan el texto por completo para no interrumpir tus partidas.
* **🎯 Compatibilidad universal de hardware:**
* **CPU:** Lectura precisa y en tiempo real de los núcleos para procesadores **Intel** y **AMD Ryzen** (con instalación asistida del controlador firmado **PawnIO** para Windows 10/11).
* **GPU:** Soporte multi-marca para tarjetas gráficas dedicadas **NVIDIA, AMD Radeon e Intel** (se oculta automáticamente si solo usas gráficos integrados).
* **FPS y Batería:** Medición real de fotogramas por segundo (`FPS`) filtrada por la ventana activa y porcentaje de batería (`BAT`) para notebooks con alerta crítica al llegar al **20%**.
* **🚦 Alertas térmicas inteligentes:** Cada temperatura cambia de color de forma independiente según su nivel: blanco neutro (`< 80 °C`), naranja de precaución (`80 °C – 90 °C`) y rojo crítico (`> 90 °C`).
* **🎨 Modo Oscuro neón y Modo Claro minimalista:** Cambia entre el tema oscuro con diseño de circuito y texto flotante o un tema claro limpio, ajusta el tamaño de fuente y calibra su posición en cualquiera de las **4 esquinas** con márgenes al píxel.
* **📥 Bandeja del sistema e inicio automático:** Minimiza la configuración junto al reloj de Windows para seguir jugando y activa el inicio automático con privilegios elevados (con opción de arrancar directamente minimizado).
* **📦 100% Portable:** Guarda tus preferencias automáticamente en un archivo `config.json` junto al ejecutable sin requerir instalación.

---

## 📥 Descarga e instalación

No necesitas instalar Python ni dependencias adicionales:
1. Ve a la sección **[Releases](../../releases)** a la derecha de esta página.
2. Descarga **`SphereTempMonitor.exe`**.
3. Ejecútalo con doble clic (si Windows SmartScreen muestra un aviso por ser una app independiente, haz clic en *Más información > Ejecutar de todas formas*).
4. Si tu PC aún no tiene el controlador de sensores **PawnIO**, el programa te preguntará al abrir si deseas instalarlo automáticamente para habilitar la lectura de temperatura de la CPU.

---

## 🎮 Guía rápida de uso

| Acción | Cómo hacerlo |
| :--- | :--- |
| **Cambiar tema visual** | Selecciona **Oscuro** o **Claro** en el menú desplegable de *Apariencia*. |
| **Mover el overlay** | Elige una de las **4 esquinas** y ajusta los márgenes **Lat**, **Sup** e **Inf** en tiempo real. |
| **Elegir datos visibles** | Marca o desmarca **CPU**, **GPU**, **FPS** o **Batería (Notebook)** según lo que necesites ver. |
| **Minimizar para jugar** | Pulsa el botón redondeado **Minimizar a la bandeja** o cierra la ventana y elige minimizar. |
| **Volver a configurar** | Haz doble clic (o clic derecho > *Abrir*) en el ícono de **SphereTempMonitor** en la bandeja del sistema. |
| **Arranque con Windows** | Activa **Iniciar automáticamente con Windows** y marca **Iniciar minimizado** para que no estorbe al encender el PC. |

---

## ⚖️ Créditos y licencias de terceros

Este proyecto integra componentes de código abierto para la lectura de sensores y métricas de rendimiento:

* **[LibreHardwareMonitor](https://github.com) (`LibreHardwareMonitorLib.dll`):** Utilizado para la lectura de sensores térmicos de CPU y GPU (NVIDIA, AMD e Intel). Distribuido bajo la licencia **Mozilla Public License 2.0 (MPL-2.0)**.
* **[PawnIO](https://github.com) (`PawnIO_setup.exe`):** Controlador de bajo nivel firmado para el acceso seguro a los sensores térmicos del procesador en Windows 10 y Windows 11. Desarrollado por namazso.
* **[Intel PresentMon](https://github.com) (`PresentMon.exe`):** Utilizado para la medición de tiempos de fotograma y cálculo de FPS. Copyright © Intel Corporation, distribuido bajo la licencia **MIT**.

---

<div align="center">
  <p>Desarrollado por <strong>TonySphere</strong></p>
</div>
