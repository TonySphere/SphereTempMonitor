
<img width="1024" height="1024" alt="logo" src="https://github.com/user-attachments/assets/6c3217a6-c444-436f-baf1-d69b8b708552" />



🚀 ¿Qué es SphereTempMonitor?



SphereTempMonitor es una herramienta minimalista y portable diseñada para gamers y entusiastas del hardware que buscan un overlay discreto, elegante y libre de bloatware. A diferencia de otros monitores pesados, corre en segundo plano con consumo mínimo de RAM y CPU, flotando siempre por encima de tus juegos en pantalla completa sin bordes y sobre la barra de tareas de Windows.



✨ Características Principales



• 👻 Overlay Transparente Click-Through: Los clics atraviesan el texto por completo para que nunca pierdas el foco de tu partida ni hagas clics accidentales sobre los números.

• 🎯 Compatibilidad Universal de Hardware:

&#x09;• 🧠 CPU: Lectura precisa para procesadores Intel y AMD Ryzen (con doble respaldo nativo del sistema).

&#x09;• 🎮 GPU: Soporte multi-marca para tarjetas gráficas NVIDIA, AMD Radeon e Intel.

&#x09;• ⚡ FPS: Medición real de fotogramas por segundo en tiempo real.

• 🚦 Alertas Térmicas Inteligentes: Cada métrica cambia de color de forma independiente según su temperatura:

&#x09;• ⚪ Normal (< 80 °C): Blanco neutro de alto contraste con sombra suave.

&#x09;• 🟠 Precaución (80 °C – 90 °C): Naranja de advertencia.

&#x09;• 🔴 Crítico (> 90 °C): Rojo intenso de alerta térmica.

• 🎨 Interfaz Personalizable (Modo Oscuro y Modo Claro):

&#x09;• Alterna al instante entre un Modo Oscuro neón con texto flotante y un Modo Claro limpio y minimalista.

&#x09;• Ubica el overlay en cualquiera de las 4 esquinas de tu monitor, ajusta el tamaño de fuente y calibra los márgenes al píxel (lateral, superior e inferior).

• 📥 Bandeja del Sistema e Inicio Automático: Minimiza la ventana de configuración a la bandeja de Windows para seguir jugando y activa el arranque automático con privilegios elevados sin ventanas emergentes de UAC.

• 📦 100 % Portable: Un único ejecutable (SphereTempMonitor.exe) sin instaladores invasivos; guarda tus ajustes automáticamente en config.json junto al programa.



🖥️ Vista Previa



💡 Tip: Arrasta tus capturas de pantalla directamente aquí cuando edites el README.md en GitHub para mostrar el Modo Oscuro, el Modo Claro y el overlay en juego.



🌙 Modo Oscuro	☀️ Modo Claro	🎮 Overlay en Pantalla

(Inserta captura Modo Oscuro)

&#x09;(Inserta captura Modo Claro)	(Inserta captura Overlay)





⬇️ Descarga e Instalación



1\. Dirígete a la sección Releases en el panel derecho de este repositorio.

2\. Descarga el archivo SphereTempMonitor.exe de la versión más reciente.

3\. Muévelo a la carpeta que prefieras (por ejemplo, tu Escritorio o una carpeta de herramientas) y ejecútalo con doble clic.



🛡️ Nota sobre Windows SmartScreen



Al tratarse de un proyecto independiente sin firma digital comercial, Windows puede mostrar una pantalla preventiva de Microsoft Defender SmartScreen la primera vez que lo abras:

1\. Haz clic en Más información.

2\. Presiona Ejecutar de todas formas.



📋 Requisitos del Sistema





Componente	Requisito

Sistema Operativo

&#x09;Windows 10 o Windows 11 (64 bits)

Permisos

&#x09;Administrador (solicitado automáticamente al abrir para leer sensores de CPU)

Dependencias

&#x09;Ninguna (todo viene empaquetado dentro del ejecutable)





⚖️ Créditos y Licencias de Terceros



SphereTempMonitor integra librerías y utilidades de código abierto desarrolladas por la comunidad. Se reconocen y agradecen explícitamente los derechos de autor de sus creadores:

• 🔧 LibreHardwareMonitor (LibreHardwareMonitorLib.dll): Utilizado para la lectura de sensores térmicos de CPU y GPU (NVIDIA, AMD Radeon e Intel). Distribuido bajo la licencia Mozilla Public License 2.0 (MPL-2.0) por los colaboradores de LibreHardwareMonitor.

• 📊 Intel PresentMon (PresentMon.exe): Utilizado para la captura de tiempos de fotograma (frametimes) y cálculo de FPS en tiempo real. Copyright © Intel Corporation, distribuido bajo la licencia MIT.

• 🐍 Python, Pillow \& pystray: Utilizados para la interfaz gráfica, renderizado visual y gestión de la bandeja del sistema.



📄 Licencia



El código fuente original de SphereTempMonitor se distribuye bajo la Licencia MIT. Consulta el archivo LICENSE para más detalles.

