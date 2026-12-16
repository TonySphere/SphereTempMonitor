from PIL import Image


def convertir_a_ico(ruta_entrada, ruta_salida):
  # Abre la imagen original en modo RGBA (con transparencia)
  img = Image.open(ruta_entrada).convert("RGBA")

  # Asegura que la imagen sea cuadrada recortando al centro si es necesario
  ancho, alto = img.size
  lado = min(ancho, alto)
  izquierda = (ancho - lado) // 2
  arriba = (alto - lado) // 2
  img = img.crop((izquierda, arriba, izquierda + lado, arriba + lado))

  # Tamaños estándar requeridos por Windows
  tamanos = [(16, 16), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)]

  # Guarda el archivo .ico con todas las resoluciones incluidas
  img.save(ruta_salida, format="ICO", sizes=tamanos)
  print(f"¡Listo! Ícono guardado en: {ruta_salida}")


if __name__ == "__main__":
  convertir_a_ico("logo.png", "SphereTempMonitor.ico")
