# Registro de cambios

Todos los cambios importantes de este proyecto se documentan en este archivo.

El formato sigue [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/)
y el versionado usa [SemVer](https://semver.org/lang/es/).

## [0.1.3] - 2026-12-21

### Añadido

- Cabeceras y pies de página enriquecidos editables directamente en la hoja, como en Word: admiten texto con formato, imágenes, tablas, listas y demás bloques del cuerpo, conservan los marcadores `{page}`, `{pages}`, `{title}` y `{date}` y se exportan a HTML y DOCX (y su texto a PDF).
- Persistencia Markdown de cabeceras/pies enriquecidos entre marcadores `<!-- md:header -->` / `<!-- md:footer -->`, independiente de la numeración y búsqueda del cuerpo.
- Botones **Insertar cabecera** e **Insertar pie** en la pestaña **Insertar** y etiquetas localizadas en español, inglés, portugués y francés.
- Bandas visuales con fondo y borde propios para distinguir la cabecera y el pie del cuerpo en el editor, con los mismos márgenes horizontales que el texto principal.
- Alineación de texto (izquierda, centro, derecha) en los bloques de cabecera y pie, aplicada en el editor y en las exportaciones HTML, DOCX y PDF.

### Cambiado

- Los diálogos de **Configurar página** y **Propiedades** gestionan la cabecera y el pie como zonas editables del documento en lugar de campos de texto plano, manteniendo compatibilidad con el formato legado del *front matter*.
- Versión actualizada a `0.1.3`.

### Corregido

- Iconos de toda la interfaz unificados con una fuente **Bootstrap Icons** incrustada (MIT): se eliminaron emojis y símbolos ausentes o defectuosos en los botones de la barra principal, la cinta, los paneles, los menús y los diálogos, y las acciones con texto incorporan ahora su icono correspondiente.

## [0.1.2] - 2026-12-20

### Añadido

- Cabeceras y pies de página configurables en la vista de página y en las exportaciones a PDF, HTML y Word (`.docx`).
- Marcadores `{page}`, `{pages}`, `{title}` y `{date}` en cabeceras y pies; en PDF se realiza una segunda pasada para conocer el total de páginas cuando se usa `{pages}`.
- Opción para mostrar la cabecera/pie en todas las páginas u omitir las primeras N (`skip_pages` en el front matter, o desde **Configurar página…** / **Propiedades**). En DOCX se usa `titlePg` para omitir la primera página y un campo condicional `IF PAGE > N` para varias.
- Comprobación de actualizaciones desde GitHub Releases (automática al iniciar y manual desde **Archivo → Buscar actualizaciones** o el botón **🔄**), con comparación SemVer y apertura de la página de descarga. Funciona con todos los formatos de distribución en Linux, Windows y macOS.
- Claves de front matter `header`, `footer` y `skip_pages` con escapado seguro para comillas, barras y saltos de línea.
- Cliente HTTPS multiplataforma (`ureq` con rustls) para la comprobación de actualizaciones.

### Cambiado

- Versión actualizada a `0.1.2`.

## [0.1.1] - 2026-12-19

### Corregido

- Exportación a PDF en macOS: corregido el error con fuentes del sistema `.ttc` (TrueType Collection). Las fuentes de macOS como Helvetica Neue, Menlo y Times New Roman están en colecciones con múltiples caras, y rusttype (usado por genpdf) no soporta seleccionar la cara correcta. Se agregó función `extract_face()` que reconstruye una fuente sfnt independiente de la cara requerida.
- 6 tests que fallaban en macOS ahora pasan: `exports_keep_syntax_colors`, `docx_and_pdf_apply_block_layout_properties`, `export_table_and_image_to_pdf_and_docx`, `exports_work`, `automatic_toc_insertion_html_anchors_and_undo`, `insert_templates_preserve_content_roundtrip_and_undo`.
- Corregida la carga de fuentes en el módulo de exportación para usar el índice de cara correcto con `ttf_parser`.

### Añadido

- Test `pdf_export_works_with_ttc_collections` para verificar exportación PDF con fuentes TTC en macOS.
- Instalador universal de Linux `rustdown-edit-<versión>-linux-x86_64.run`: autocontenido, instala el programa, el acceso al menú y los iconos en cualquier distribución (por usuario en `~/.local` o con `--system` en `/usr/local`) y admite `--uninstall`.
- Paquete `.rpm` para Fedora, RHEL, openSUSE y derivados.
- Paquete `.AppImage` portable de un solo archivo para cualquier distribución.
- `install.sh` incluido en el `.tar.gz` de Linux para instalar sin root o desinstalar.

## [0.1.0] - 2026-12-19

Primera versión pública de **rustdown-edit**.

### Añadido

- Editor Markdown WYSIWYG por bloques con títulos, párrafos, citas, listas anidadas, listas de tareas, líneas horizontales, código, tablas, imágenes y fórmulas.
- Formato de caracteres: negrita, cursiva, subrayado, tachado, código, resaltado, superíndice, subíndice, color, fuente, tamaño y enlaces.
- Pincel de formato, borrado de formato y estilos reutilizables.
- Vistas de **Página** (A3, A4, A5, Carta y Legal; orientación y márgenes configurables) y **Web**.
- Exportación a PDF, HTML, Word (`.docx`), texto plano y Markdown, conservando colores, fuentes, alineación y resaltado de sintaxis.
- Tablas con operaciones de filas y columnas, alineación, ordenación, celdas editables, leyendas y numeración.
- Edición de imágenes: texto alternativo, pie de imagen, escala, tamaño y alineación.
- Bloques de código con resaltado de sintaxis para 27 lenguajes.
- Búsqueda y reemplazo con expresiones regulares, distinción de mayúsculas y resaltado de coincidencias.
- Panel de índice y navegación por encabezados.
- Plantillas integradas (informe, carta, artículo), numeración de figuras y tablas.
- Soporte de notas al pie, listas de tareas GFM, *front matter* y preservación de HTML y atributos desconocidos.
- Autoguardado y recuperación de cambios sin guardar.
- Interfaz tipo cinta con pestañas, paneles de propiedades y miniaturas, temas claro y oscuro, tres densidades, zoom y atajos de teclado personalizables.
- Interfaz disponible en español, inglés, portugués y francés.
- Fuentes del sistema con respaldo para otros alfabetos (CJK, árabe, hebreo, devanagari, tailandés, etc.).

### Corregido

- El título de la ventana muestra el nombre de la aplicación y la versión (`rustdown-edit v0.1.0`).
- En Linux/Wayland se usa el marco Adwaita de la ventana: muestra el título y permite maximizar o restaurar con doble clic en la cabecera.
- El autoguardado puede sobrescribir un archivo existente también en Windows.

### Añadido

- Icono propio de la aplicación en formato PNG multirresolución, ICO (Windows), ICNS (macOS) y iconos del tema hicolor (Linux).
- Icono integrado en la ventana, la barra de tareas, el ejecutable y el instalador de Windows, el bundle `.dmg` de macOS y el paquete `.deb`/escritorio de Linux.
- Flujo de GitHub Actions que compila, prueba y empaqueta instaladores para Windows, macOS (Apple Silicon e Intel) y Linux.
- Instalador NSIS y versión portable ZIP para Windows.
- Paquete `.dmg` para macOS y paquetes `.deb` y `.tar.gz` para Linux.
- Archivo `LICENSE` (MIT) y este `CHANGELOG.md`.

### Cambiado

- README con el icono y la cabecera centrados, instrucciones para descargar e instalar desde los Releases generados por GitHub Actions y avisos detallados sobre los instaladores sin firmar de Windows y macOS.
- `.gitignore` ampliado para excluir artefactos de empaquetado y archivos temporales.

### Cambiado

- Nombre oficial del proyecto y del ejecutable: `rustdown-edit`.

[Sin publicar]: https://github.com/ivanimatrix/rustdown-edit/compare/v0.1.3...HEAD
[0.1.3]: https://github.com/ivanimatrix/rustdown-edit/releases/tag/v0.1.3
[0.1.2]: https://github.com/ivanimatrix/rustdown-edit/releases/tag/v0.1.2
[0.1.1]: https://github.com/ivanimatrix/rustdown-edit/releases/tag/v0.1.1
[0.1.0]: https://github.com/ivanimatrix/rustdown-edit/releases/tag/v0.1.0