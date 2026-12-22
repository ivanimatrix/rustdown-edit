<div align="center">
  <img src="assets/icon.png" width="128" height="128" alt="Icono de rustdown-edit" />

  <h1>rustdown-edit</h1>

  <p><strong>Editor Markdown WYSIWYG de escritorio</strong>: escribe y da formato como en un procesador de textos, pero guardas tus documentos como Markdown estándar.</p>

  <p>Disponible para <strong>Windows</strong>, <strong>macOS</strong> y <strong>Linux</strong>.</p>
</div>

---

## Descargar e instalar

Los instaladores de **Windows**, **macOS** y **Linux** se generan automáticamente con **GitHub Actions** al publicar una etiqueta `v*` y se adjuntan a la página de [**Releases**](https://github.com/ivanimatrix/rustdown-edit/releases). Entra en la última versión, despliega **Assets** y descarga el archivo correspondiente a tu sistema.

> Si todavía no hay una Release publicada, también puedes descargar los paquetes generados por el último flujo de trabajo desde la pestaña **Actions** → **Build y Release** → **Artifacts**.

### Windows (x86_64)

- **Instalador recomendado**: `rustdown-edit-0.1.3-windows-x86_64-setup.exe`. Ejecútalo y sigue el asistente; crea accesos directos en el menú Inicio y el escritorio.
- **Versión portable**: `rustdown-edit-0.1.3-windows-x86_64.zip`. Descomprímelo y ejecuta `rustdown-edit.exe`.

> **Aviso: instalador y ejecutable sin firmar.** El paquete de Windows no está firmado digitalmente, por lo que SmartScreen puede mostrar «Windows protegió tu PC» o advertir de que el editor es desconocido. Es un aviso esperado en un proyecto sin certificado de firma de código; no significa que el archivo esté dañado si lo descargaste desde **Releases**.
>
> **Cómo instalar en Windows:**
>
> 1. Descarga el `.exe` (instalador) o el `.zip` (portable) desde **Releases**.
> 2. Si SmartScreen bloquea el instalador, pulsa **Más información** y después **Ejecutar de todas formas**.
> 3. Si usas el `.zip`, descomprímelo, haz clic derecho en `rustdown-edit.exe` → **Propiedades**, marca **Desbloquear** si aparece y pulsa **Aceptar**.
> 4. Ejecuta el instalador y completa el asistente, o abre directamente `rustdown-edit.exe` si elegiste la versión portable.

### macOS

- **Apple Silicon (M1/M2/M3/M4…)**: `rustdown-edit-0.1.3-macos-arm64.dmg`.
- **Intel**: `rustdown-edit-0.1.3-macos-x86_64.dmg`.

Abre el `.dmg`, arrastra **rustdown-edit** a la carpeta **Aplicaciones** y ábrelo desde Launchpad.

> **Aviso: aplicación sin firmar ni notarizar.** Como el `.dmg` y la app no están firmados por Apple, macOS puede mostrar «No se puede abrir rustdown-edit porque proviene de un desarrollador no identificado» o indicar que la aplicación está dañada. Es lo esperado en una app distribuida sin certificado de desarrollador de Apple.
>
> **Cómo instalar y abrir en macOS:**
>
> 1. Descarga el `.dmg` correspondiente desde **Releases**, ábrelo y arrastra **rustdown-edit** a **Aplicaciones**. Cierra el `.dmg`.
> 2. En **Aplicaciones**, haz clic derecho (o Control + clic) sobre **rustdown-edit** y elige **Abrir**. Confirma con **Abrir**.
> 3. Si macOS sigue bloqueándola, ve a **Ajustes del Sistema → Privacidad y seguridad** y pulsa **Abrir de todos modos**.
> 4. Si aparece un mensaje de que la app está dañada, ejecuta en Terminal:
>
>    ```bash
>    xattr -dr com.apple.quarantine /Applications/rustdown-edit.app
>    ```
>
>    y vuelve a abrirla.

### Linux (x86_64)

- **Instalador universal (cualquier distribución)**: `rustdown-edit-0.1.3-linux-x86_64.run`

  ```bash
  sh rustdown-edit-0.1.3-linux-x86_64.run
  ```

  Instala el programa, el acceso al menú de aplicaciones y los iconos solo para tu usuario en `~/.local` (sin root). Para instalarlo para todos los usuarios en `/usr/local`:

  ```bash
  sudo sh rustdown-edit-0.1.3-linux-x86_64.run --system
  ```

  Para desinstalar, vuelve a ejecutar el mismo archivo con `--uninstall`.

- **Debian / Ubuntu / derivados**: `rustdown-edit_0.1.3_amd64.deb`

  ```bash
  sudo apt install ./rustdown-edit_0.1.3_amd64.deb
  ```

- **Fedora / RHEL / openSUSE / derivados**: `rustdown-edit-0.1.3-1.x86_64.rpm`

  ```bash
  sudo dnf install ./rustdown-edit-0.1.3-1.x86_64.rpm
  ```

- **AppImage (cualquier distribución, un solo archivo)**: `rustdown-edit-0.1.3-linux-x86_64.AppImage`

  ```bash
  chmod +x rustdown-edit-0.1.3-linux-x86_64.AppImage
  ./rustdown-edit-0.1.3-linux-x86_64.AppImage
  ```

- **Portable con instalador manual**: `rustdown-edit-0.1.3-linux-x86_64.tar.gz`

  ```bash
  tar -xzf rustdown-edit-0.1.3-linux-x86_64.tar.gz
  ./install.sh
  ```

  El `.tar.gz` incluye `install.sh`, `rustdown-edit.desktop` y la carpeta `icons/` para instalar o integrar el acceso al menú de aplicaciones manualmente.

Funciona tanto en **X11** como en **Wayland**. Para ejecutar el programa necesitas las bibliotecas gráficas habituales (`libxkbcommon0`, `libx11-6`, `libgl1`, `libegl1`; `libwayland-client0` es recomendable). En Wayland, el icono del dock y de la barra de tareas se obtiene del archivo `.desktop` instalado por el instalador (`.run`, `.deb` o `.rpm` lo configuran automáticamente).

---

## Primeros pasos

1. Abre un documento con **Archivo → Abrir** o crea uno nuevo con **Archivo → Nuevo**.
2. Escribe directamente en la página: lo que ves es lo que se exporta.
3. Selecciona texto y usa la cinta superior para aplicar formato.
4. Guarda con **Ctrl/Cmd + S**. El archivo se guarda como `.md` estándar.
5. Exporta desde **Archivo → Exportar** a **PDF, HTML, Word (`.docx`), texto o Markdown**.
6. Comprueba si hay una versión nueva con **Archivo → Buscar actualizaciones** o el botón de actualizaciones de la barra superior. La aplicación consulta GitHub Releases directamente, así que funciona en todos los paquetes (`.run`, `.deb`, `.rpm`, `.AppImage`, `.exe`, `.dmg`).

También puedes abrir un archivo desde la línea de comandos:

```bash
rustdown-edit documento.md
```

---

## Qué puedes hacer

### Edición y formato

- Párrafos, títulos (1–6), citas, listas anidadas, listas de tareas, líneas horizontales, bloques de código, tablas, imágenes y fórmulas.
- **Negrita**, *cursiva*, <u>subrayado</u>, ~~tachado~~, `código`, resaltado, superíndice, subíndice, enlaces, color, fuente y tamaño de letra.
- Pincel de formato, borrado de formato y estilos reutilizables con nombre.
- Alineación, sangría, interlineado y espacio posterior por bloque.
- **Cabeceras y pies de página enriquecidos editables en la hoja** (consulta la sección siguiente).

### Cabeceras y pies de página

- Se editan **directamente en la hoja**, como en Word, y admiten texto con formato, imágenes, tablas, listas y cualquier otro bloque del cuerpo.
- Aparecen en bandas visuales con fondo y borde propios, alineadas con los mismos márgenes izquierdo y derecho que el texto principal.
- Admiten alineación izquierda, centro y derecha por párrafo, aplicada también en las exportaciones HTML, DOCX y PDF.
- Se insertan desde **Insertar → Cabecera** o **Insertar → Pie**, y se editan, eliminan o gestionan desde la banda de la hoja, **Configurar página…** o el panel de **Propiedades**.
- Sustituyen los marcadores `{page}`, `{pages}`, `{title}` y `{date}` también dentro de los bloques enriquecidos.
- Se guardan en Markdown entre `<!-- md:header -->` / `<!-- md:footer -->` (ver *Cómo se guarda el formato*); las claves `header` y `footer` legadas del *front matter* siguen funcionando como texto plano.

### Tablas

Inserta una tabla con el botón de tabla de la cinta o desde *Insertar → Tabla* (eligiendo filas y columnas). Puedes:

- Insertar, duplicar, mover y eliminar filas y columnas.
- Alinear cada columna a izquierda, centro o derecha.
- Ordenar por columna (A→Z / Z→A, también numéricamente).
- Añadir y editar leyendas y numeración de tablas.
- Navegar con **Tab** (salta a la celda siguiente; en la última añade una fila) y **Enter** (baja a la celda de abajo o crea la fila).

### Bloques de código

- Resaltado de sintaxis en pantalla y en las exportaciones para **27 lenguajes** (Rust, Python, JavaScript, TypeScript, Java, C, C++, C#, Go, PHP, Ruby, Swift, Kotlin, SQL, Bash, PowerShell, HTML, CSS, JSON, YAML, TOML, etc.).
- Elige el lenguaje desde la cabecera del bloque o desde la cinta.
- Dentro del bloque, **Tab** inserta tabulación y **Ctrl/Cmd + Enter** sale a un párrafo nuevo.

### Imágenes

- Inserta imágenes del equipo y edítalas desde el menú contextual: texto alternativo, pie de imagen, escala, tamaño (mm) y alineación.
- Las imágenes se muestran en el editor y se incluyen en las exportaciones.

### Vistas de documento

- **Página**: hoja A3, A4, A5, Carta o Legal, en vertical u horizontal, con márgenes configurables y saltos de página orientativos.
- **Web**: flujo continuo de ancho completo, similar a una página HTML.

### Búsqueda, navegación y documentación

- **Buscar y reemplazar** con expresiones regulares, distinción de mayúsculas y resaltado de coincidencias.
- **Índice y navegación** por encabezados (panel lateral).
- **Plantillas** integradas: informe, carta y artículo.
- **Numeración** automática de figuras y tablas.
- Notas al pie, listas de tareas, *front matter* YAML y conservación de contenido HTML desconocido.

### Interfaz

- Cuatro idiomas: **español, inglés, portugués y francés**.
- Temas **claro y oscuro**, tres diseños (minimalista, equilibrado y cinta clásica), densidad de interfaz y zoom.
- Iconografía consistente en toda la interfaz con la fuente **Bootstrap Icons** incrustada (MIT): sin emojis ni glifos ausentes, con botones de acción que combinan icono y etiqueta en la barra principal, la cinta, los paneles, los menús y los diálogos.
- Paneles de **propiedades** y **miniaturas** de página.
- **Atajos de teclado personalizables** en Ajustes.
- **Autoguardado** cada 5 segundos con recuperación automática al reabrir el archivo.
- **Comprobación de actualizaciones** desde GitHub Releases, automática al iniciar y manual desde **Archivo → Buscar actualizaciones**.

---

## Atajos de teclado

En macOS usa **⌘ Cmd** donde dice **Ctrl**.

| Acción | Atajo |
|---|---|
| Nuevo / Abrir / Guardar | Ctrl + N / Ctrl + O / Ctrl + S |
| Guardar como | Ctrl + Shift + S |
| Deshacer / Rehacer | Ctrl + Z / Ctrl + Shift + Z |
| Buscar / Reemplazar | Ctrl + F / Ctrl + H |
| Negrita / Cursiva / Subrayado | Ctrl + B / Ctrl + I / Ctrl + U |
| Resaltado | Ctrl + Shift + H |
| Superíndice / Subíndice | Ctrl + Shift + . / Ctrl + Shift + , |
| Copiar / aplicar formato | Ctrl + Shift + C / Ctrl + Shift + V |
| Borrar formato | Ctrl + Shift + M |
| Panel de navegación | Ctrl + Shift + O |
| Zoom + / − / 100 % | Ctrl + = / Ctrl + − / Ctrl + 0 |

Puedes cambiar estos atajos desde **Ajustes** (icono de engranaje).

---

## Cómo se guarda el formato

Tus documentos son archivos Markdown (`.md`) normales. Los formatos que Markdown no incluye de serie se guardan con HTML en línea y un bloque YAML al principio del archivo:

```markdown
---
page: A4
orientation: portrait
margin: 25
mode: page
size: 12
lang: es
header: "Informe — {title} ({date})"
footer: "Página {page} de {pages}"
skip_pages: 0
---

# Título <span style="color:#1f6feb">azul</span>

Texto <span style="font-family:'Georgia';font-size:16pt;color:#d1242f">grande y rojo</span>, **negrita**, *cursiva* y <u>subrayado</u>.
```

Las cabeceras y pies de página enriquecidos (texto con formato, imágenes, tablas, listas…) se guardan como bloques Markdown normales entre marcadores de comentario HTML, de modo que siguen siendo legibles y editables en cualquier visor:

```markdown
<!-- md:header -->

**Informe** — {title}

![Logotipo](logo.png)

<!-- /md:header -->

# Contenido del cuerpo

<!-- md:footer -->

Página {page} de {pages}

| Área | Responsable |
|---|---|
| Ventas | Ana |

<!-- /md:footer -->
```

Admiten los marcadores `{page}`, `{pages}`, `{title}` y `{date}`, que se sustituyen también en los bloques enriquecidos. Se insertan y editan directamente en la hoja (botón de cierre en la etiqueta de la zona para quitarlas). En el editor, la cabecera y el pie aparecen en bandas con fondo y borde propios, alineadas con los mismos márgenes izquierdo y derecho que el texto principal, y sus párrafos admiten la misma alineación (izquierda, centro, derecha) que el contenido normal, también al exportar a HTML, DOCX y PDF.

Por compatibilidad, las claves `header` y `footer` del *front matter* YAML siguen funcionando como cabecera/pie de texto plano y se usan cuando no hay bloques enriquecidos:

```yaml
header: "Informe — {title} ({date})"
footer: "Página {page} de {pages}"
skip_pages: 0
```

`skip_pages` omite la cabecera y el pie en las primeras N páginas (`0` las muestra en todas). También puedes gestionar la cabecera y el pie desde **Configurar página…** o el panel de **Propiedades**.

Así el documento sigue siendo legible y editable en cualquier visor Markdown. Ten en cuenta que algunos visores (por ejemplo, vistas previas que bloquean estilos HTML) pueden mostrar los colores o tamaños de forma limitada; rustdown-edit conserva toda la información al abrir y guardar.

---

## Autoguardado y recuperación

Mientras editas un documento guardado, rustdown-edit crea un archivo oculto junto a él (`.<nombre>.md.autosave`). Si la aplicación se cierra inesperadamente, al volver a abrir ese documento se recuperan los cambios sin guardar. Al guardar o descartar los cambios, el autoguardado se elimina automáticamente.

---

## Limitaciones conocidas

- La selección con el ratón no abarca varios párrafos a la vez (las flechas con Shift sí permiten seleccionar entre bloques).
- En PDF, el subrayado y el tachado no se dibujan y los enlaces no son clicables; HTML y Word sí los conservan. El interlineado por bloque se aplica solo como ajuste general en PDF.
- La escritura de derecha a izquierda (árabe, hebreo) se muestra con los glifos correctos, pero sin ligaduras ni orden bidireccional completo.
- En las tablas, el formato de carácter de la cinta no se aplica dentro de las celdas y no hay selección entre celdas.
- Los saltos de página en pantalla son aproximados; el PDF pagina de forma real.
- Los instaladores de Windows y macOS no están firmados digitalmente.

---

## Compilar desde el código fuente

Requiere **Rust 1.81 o superior**.

```bash
cargo build --release
cargo test
```

El ejecutable queda en `target/release/` (`rustdown-edit` o `rustdown-edit.exe`).

En Linux, para compilar instala antes las dependencias del sistema:

```bash
sudo apt-get install -y libxkbcommon-dev libwayland-dev libx11-dev libgl1-mesa-dev
```

Para generar los instaladores localmente puedes usar los scripts de `packaging/`; en GitHub, el flujo `.github/workflows/release.yml` los crea automáticamente al publicar una etiqueta `v*`.

---

## Licencia

Este proyecto se distribuye bajo la licencia **MIT**. Consulta el archivo [LICENSE](LICENSE).

La interfaz incrusta [Bootstrap Icons](https://icons.getbootstrap.com/) v1.11.3 bajo licencia MIT; consulta [assets/fonts/bootstrap-icons-LICENSE.txt](assets/fonts/bootstrap-icons-LICENSE.txt).
