[README.md](https://github.com/user-attachments/files/36388534/README.md)
# SphereTempMonitor
Monitor de rendimiento y temperaturas en tiempo real ultra ligero para Windows
SphereTempMonitor

SphereTempMonitor es un monitor de rendimiento y temperaturas en tiempo real ultra ligero para Windows, diseñado con un overlay transparente (click-through) que se mantiene siempre visible sobre juegos en pantalla completa sin bordes y sobre la barra de tareas sin interferir con tus clics.

Características principales

• Overlay transparente siempre visible: Muestra las métricas en pantalla con contorno sombreado de alto contraste y traspaso total de clics (click-through) para no interrumpir tus partidas.
• Compatibilidad universal de hardware:
	• CPU: Lectura precisa para procesadores Intel y AMD (con doble respaldo nativo del sistema).
	• GPU: Soporte para tarjetas gráficas NVIDIA, AMD Radeon e Intel.
	• FPS: Medición de fotogramas por segundo en tiempo real.
• Alertas visuales inteligentes: Cambia automáticamente el color de la temperatura individual según su nivel:
	• Normal (< 80 °C): Blanco neutro.
	• Precaución (80 °C – 90 °C): Naranja.
	• Crítico (> 90 °C): Rojo.
• Interfaz moderna y personalizable:
	• Modo Oscuro y Modo Claro: Alterna entre una interfaz oscura con diseño neón y una interfaz clara minimalista.
	• Posición y márgenes al píxel: Elige cualquiera de las 4 esquinas de la pantalla, ajusta el tamaño de fuente y define márgenes laterales, superiores e inferiores.
	• Métricas configurables: Activa o desactiva CPU, GPU y FPS de forma independiente.
• Bandeja del sistema e inicio automático: Minimiza la ventana de configuración a la bandeja de Windows para seguir jugando y activa el inicio automático con privilegios elevados sin ventanas emergentes.
• 100 % Portátil: No requiere instalación; guarda sus preferencias automáticamente en un archivo config.json junto al ejecutable.

Descarga e instalación

1. Ve a la sección Releases de este repositorio (en el panel derecho).
2. Descarga el archivo SphereTempMonitor.exe de la última versión publicada.
3. Colócalo en cualquier carpeta de tu PC y haz doble clic para ejecutarlo.

Nota sobre Windows SmartScreen

Al tratarse de una aplicación independiente sin firma digital comercial, la primera vez que la ejecutes Windows podría mostrar una advertencia de SmartScreen. Para abrirla, haz clic en Más información y luego en Ejecutar de todas formas.

Requisitos del sistema

• Sistema operativo: Windows 10 o Windows 11 (64 bits).
• Permisos: Requiere ejecutarse como Administrador (solicitado automáticamente al abrir) para acceder a los sensores térmicos del procesador.

Créditos y Licencias de Terceros

Este proyecto utiliza componentes de código abierto para la lectura de sensores de hardware y métricas de rendimiento. Se agradecen y reconocen los derechos de autor de sus respectivos desarrolladores:
• LibreHardwareMonitor (LibreHardwareMonitorLib.dll): Utilizado para la lectura de sensores térmicos de CPU y GPU (NVIDIA, AMD e Intel). Distribuido bajo la licencia Mozilla Public License 2.0 (MPL-2.0) por los colaboradores del proyecto LibreHardwareMonitor.
• Intel PresentMon (PresentMon.exe): Utilizado para la captura de tiempos de fotograma y cálculo de FPS en tiempo real. Copyright (c) Intel Corporation, distribuido bajo la licencia MIT.
• Python, Pillow y pystray: Utilizados para la interfaz gráfica y la gestión de la bandeja del sistema.

Licencia del proyecto

El código fuente original de SphereTempMonitor se distribuye bajo la licencia MIT. Consulta el archivo LICENSE en este repositorio para más detalles.
