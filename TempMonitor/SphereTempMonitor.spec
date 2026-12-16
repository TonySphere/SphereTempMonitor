# -*- mode: python ; coding: utf-8 -*-


a = Analysis(
    ['overlay.pyw'],
    pathex=[],
    binaries=[],
    datas=[('icono.ico', '.'), ('logo.png', '.'), ('*.dll', '.'), ('PawnIO_setup.exe', '.'), ('fondo.png', '.'), ('PresentMon.exe', '.')],
    hiddenimports=['clr', 'pynvml', 'pystray', 'PIL._tkinter_finder'],
    hookspath=[],
    hooksconfig={},
    runtime_hooks=[],
    excludes=['PySide6', 'matplotlib', 'numpy'],
    noarchive=False,
    optimize=0,
)
pyz = PYZ(a.pure)

exe = EXE(
    pyz,
    a.scripts,
    a.binaries,
    a.datas,
    [],
    name='SphereTempMonitor',
    debug=False,
    bootloader_ignore_signals=False,
    strip=False,
    upx=True,
    upx_exclude=[],
    runtime_tmpdir=None,
    console=False,
    disable_windowed_traceback=False,
    argv_emulation=False,
    target_arch=None,
    codesign_identity=None,
    entitlements_file=None,
    uac_admin=True,
    icon=['icono.ico'],
)
