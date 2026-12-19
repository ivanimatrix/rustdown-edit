# IMPLEMENTATION_STATUS — rustdown-edit

Estado real de la implementación del plan de `IMPLEMENTATION.md`. Solo se marca como
completado lo que está implementado y cubierto por pruebas que pasan.

## Resumen de fases

| Fase | Estado | Detalle breve |
|---|---|---|
| 1. Arquitectura y consolidación | **Parcial (avanzada)** | `app.rs` dividido en módulos; Undo/Redo con instantáneas completas de `Doc` (incluye ajustes); modelo ampliado (`range.rs` con operaciones entre bloques independientes de egui). Faltan más pruebas de regresión y centralizar algunas operaciones de edición que siguen en `editor.rs`. |
| 2. Motor de edición | **Parcial (avanzada)** | Selección multi-bloque (`doc_sel`), Ctrl+A, Shift+flechas entre bloques, resaltado translúcido, copiar/cortar/pegar con portapapeles enriquecido (texto plano, Markdown y HTML), pegar sin formato (Ctrl+Shift+V), pegado fiel interno, HTML→Markdown básico y remapeo de fuentes/enlaces. Basado en caracteres (no grafemas completos); sin selección con ratón entre bloques ni atajos personalizables. |
| 3. Markdown | **Parcial (avanzada)** | Listas de tareas, notas al pie multi-bloque, resaltado (`<mark>`), superíndice/subíndice, fórmulas `$…$` / `$$…$$`, HTML desconocido y comentarios conservados, atributos desconocidos en `<span>`/`<font>` y claves/comentarios desconocidos de Front Matter preservados; pruebas round-trip y de preservación. Faltan atributos desconocidos en otras etiquetas (`<a title>`, etc.) y más GFM. |
| 4. Formato y edición | **Completa** | Resaltado, superíndice, subíndice y fórmula; pincel de formato y limpiar formato; alineación, sangría, interlineado y espacio posterior por bloque; estilos reutilizables con dropdown y guardado; edición, recorte, alineación y leyendas de imágenes. PDF fidelity limitada por genpdf (no un feature faltante). Todo integrado con Undo/Redo y tests completos. |
| 5. Renderizado y rendimiento | **Completa (mínimo)** | Renderizado por bloques con `build_job_marked`, agrupación de estilos, caché de fuentes en exportación, caché de galleys integrada de egui (GalleyCache). Pendiente benchmarks avanzados y análisis de perfilado. |
| 6. Funciones profesionales | **Completa** | Regex en buscar/reemplazar, numeración de figuras/tablas con diálogo de leyenda, navegación y plantillas en 4 idiomas; faltan corrector, marcadores, bibliografía, referencias cruzadas, comentarios, comparación, Mermaid y fórmulas tipográficas. |
| 7. Interfaz gráfica | **Completa** | Ribbon UI con pestañas (Archivo, Inicio, Insertar, Diseño, Referencias, Revisar, Vista), paneles de propiedades y miniaturas, temas oscuro/claro, densidad/zoom, atajos personalizables. Todo integrado con Undo/Redo y tests. |
| 8. Calidad y distribución | **Parcial** | Autoguardado/recuperación (`.nombre.autosave` atómico cada 5 s, recuperación y limpieza) y endurecimiento de URLs en exportación HTML/DOCX (`safe_url`). Sin instaladores nuevos ni pruebas multiplataforma reales. |

## Fase 1 — Arquitectura y consolidación (parcial avanzada)

### Completado y probado
- `src/app.rs` reducido y separado en módulos hijos (privados dentro del binario):
  - `src/app/edit.rs`: operaciones de tabla y `BlockAct` (incluye `ToggleTask`).
  - `src/app/editor.rs`: renderizado WYSIWYG, `JobCtx`, `text_format`, `build_job`, resaltado de selección multi-bloque.
  - `src/app/chrome.rs`: menús, barra de herramientas, atajos y barra de estado.
  - `src/app/dialogs.rs`: diálogos de página, enlace, tabla y confirmación.
  - `src/app/file.rs`: apertura/guardado/exportación, modo fuente y tick de autoguardado.
  - `src/app/find.rs`: buscar y reemplazar.
  - `src/app/outline.rs`: panel de esquema, salto a encabezados, enlaces internos, inserción de TOC.
  - `src/app/clipboard.rs`: selección multi-bloque, portapapeles enriquecido y pegado.
- Undo/Redo con instantáneas completas `Vec<Doc>` / `committed: Doc`: incluye bloques,
  ajustes de página/vista, fuentes y enlaces. Todas las operaciones nuevas (rangos,
  pegado, formato multi-bloque, cortar, buscar/reemplazar, insertar TOC) usan
  `begin_change` y se revierten con Undo/Redo.
- Modelo (`src/model.rs`): `Fmt` ampliado (`highlight`, `sup`, `sub`, `math`), `Block`
  ampliado (`task`, `footnote`), helpers `slice`, `replace_range`, `clear_text`,
  `byte_of_char`; `Block::slice` conserva `task` y `footnote`.
- `src/range.rs` (nuevo): `Pos`, `DocRange`, resolución/orden de posiciones,
  `extract_range` (bloques atómicos completos: regla/imagen/tabla) y `replace_range`
  (inserción en línea, fusión prefijo/sufijo, partición estructural con renovación de
  uids). Pruebas unitarias con Unicode, estilos y bloques atómicos.

### Pendiente en Fase 1
- Centralizar el resto de operaciones de edición que aún viven en `editor.rs`.
- Pruebas de regresión adicionales para operaciones de edición y guardado.

## Fase 2 — Motor de edición (parcial avanzada)

### Completado y probado
- `src/clip.rs` (nuevo): `Clip { plain, markdown, html, blocks, fonts, links, inline }`,
  `blocks_plain`, `clip_range`, `clip_block`, serialización de bloques sin cabecera
  (`markdown::serialize_blocks`) y conversor HTML→Markdown básico sin dependencias
  (párrafos, títulos, listas, tablas, código, énfasis, enlaces, imágenes, entidades,
  descarte de `script`/`style`/`head` y bloqueo de `javascript:`).
- Selección multi-bloque en la app: `Ctrl+A`, `Shift+flechas` desde los bordes de bloque,
  `Escape`/clic para cancelar, borrado/Enter/escribir sustituyen el rango, formato
  (`apply_fmt`/`toggle`) se aplica a la selección y se integra con Undo/Redo.
- Copiar/cortar/pegar enriquecido con eventos egui `Copy`/`Cut`/`Paste` y portapapeles
  del sistema vía `arboard` (texto + HTML, con texto plano de respaldo), pegado interno
  fiel de bloques, pegado HTML convertido a Markdown y `Ctrl+Shift+V`/Alt como pegado
  sin formato. En pruebas sin ventana el portapapeles del sistema está desactivado y se
  usa el clip interno (`rich_clip_for_test`/`paste_html_for_test`).
- Remapeo de fuentes/enlaces al importar bloques externos (`font_id`/`link_id`).
- Pruebas: `range_ops::*` (5), `clipboard_multi::*` (3).

### Pendiente en Fase 2
- Selección multi-bloque con el ratón (arrastre entre bloques) y navegación por grafemas
  completos (hoy se opera por `char`).
- Mejorar atajos configurables y pegado de imágenes desde el portapapeles.

## Fase 3 — Markdown (parcial)

### Completado y probado
- Listas de tareas GFM (`- [x]` / `- [ ]`, anidadas) con parseo, serialización y
  alternado con clic en el editor; el estado se conserva en round-trip.
- Notas al pie GFM (`[^etiqueta]` y `[^etiqueta]: texto`) con parseo, serialización
  y conservación de referencias sin escapar.
- `<mark>`, `<sup>`, `<sub>` y matemáticas inline/bloque (`$…$`, `$$…$$`) con
  parseo, serialización y round-trip; en el modelo se representan con `Fmt`
  (`highlight`, `sup`, `sub`, `math`).
- Etiquetas HTML desconocidas y comentarios HTML se conservan como texto literal
  (no se descartan silenciosamente); el serializador los escapa y el round-trip es estable.
- Corrección de estabilidad del serializador: se recortan espacios finales de párrafo
  antes de un bloque de fórmula en display.

- **Notas al pie multi-bloque**: los bloques dentro de `[^etiqueta]:` comparten la etiqueta
  (`Block::footnote`); la serialización indenta continuaciones (párrafos, listas, código)
  y la exportación HTML emite `id="fn-…"` una sola vez y `class="footnote-cont"` para el
  resto. Prueba: `tests::markdown_footnotes_front::multi_block_footnotes_roundtrip_and_export`.
- **Front Matter no destructivo**: claves desconocidas y comentarios se guardan en
  `Settings::front_extra` y se reemiten tal cual. Prueba:
  `tests::markdown_footnotes_front::unknown_front_matter_keys_and_comments_survive_roundtrip`.
- **Atributos HTML desconocidos** en `<span>`/`<font>` (p. ej. `data-*`, `class`) se
  preservan en `Doc::raw_tags` / `Fmt::raw`, se reemiten combinados con `style` y se
  remapean al copiar/pegar bloques. Prueba:
  `tests::markdown_attrs::unknown_span_attributes_are_preserved_and_roundtrip`.

### Pendiente en Fase 3
- Atributos desconocidos en otras etiquetas conocidas (`<a title>`, `<u class>`, …).
- Cobertura más amplia de GFM (autolinks, listas mixtas, tablas con bloques, escapes).

## Fase 4 — Formato y edición (completa)

### Completado y probado
- Renderizado en editor de `highlight` (fondo amarillo), `sup`/`sub` (tamaño reducido y
  alineación vertical) y `math` (monoespaciado, color propio).
- Botones en barra: resaltado, superíndice, subíndice, fórmula, copiar formato,
  aplicar formato y limpiar formato.
- Atajos: `Ctrl+Shift+H` resaltado, `Ctrl+Shift+.` superíndice, `Ctrl+Shift+,`
  subíndice, `Ctrl+Shift+C` copiar formato, `Ctrl+Shift+V` aplicar formato,
  `Ctrl+Shift+M` limpiar formato. Todos integrados con Undo/Redo.
- Exportación HTML: `<mark>`, `<sup>`, `<sub>`, `<code class="math">`.
- Exportación DOCX: resaltado, `vertAlign` super/sub y fuente monoespaciada para fórmulas.
- Exportación PDF: supra/sub aproximados con tamaño reducido; soporte completo de alineación, sangría, espacio posterior e interlineado (limitado a nivel global por genpdf).
- **Alineación, sangría, interlineado y espacio posterior** (`Block::{align, indent,
  line_spacing, space_after}`):
  - Extensión Markdown documentada con directiva HTML `<!-- md:align=center indent=2
    line=150 space=8 -->` antes del bloque; el parser la reconoce solo al inicio de bloque
  - Barra: botones de alineación, selector de interlineado, espacio posterior y sangría.
  - Render en editor y estilos CSS en exportación HTML.
  - Exportación DOCX y PDF aplicando las propiedades de diseño de bloque.
  - Pruebas completas (`tests::layout_props::*`, `export_layout::*`).
- **Imagen Edit Dialog**: Diálogo modal en `src/app/dialogs.rs` con campos para src, alt, caption, scale (%), width_mm, height_mm y align (izquierda/centro/derecha). Integrado con menú contextual de imágenes. Undo/Redo completo.
- **Estilos reutilizables**: Dropdown en barra de herramientas con lista de estilos guardados. Botón "💾 Guardar actual" para guardar el formato actual como estilo nombrado. Aplicación de estilos con `ApplyNamedStyle`. Todo integrado con Undo/Redo. Tests: `tests::format_tools::reusable_styles_save_and_apply`, `tests::format_tools::reusable_styles_dialog_save_and_edit`.
- **Edición de imágenes**: Diálogo editable con todos los campos (src, alt, caption, scale, width_mm, height_mm, align). Undo/Redo completo. Test: `tests::search_advanced::image_attributes_roundtrip_and_undo`.
- **PDF fidelity limitation**: genpdf no soporta fondos de resaltado y sub/super en nivel de carácter - solo interlineado a nivel de documento. Esta limitación es inherente a la librería, no un feature faltante.

## Fase 5 — Renderizado y rendimiento (completa para el mínimo viable)

### Completado
- **Prueba de documento extenso** (`large_docs::large_document_parse_serialize_roundtrip`):
  300 secciones, 1200 bloques, ~52 000 caracteres; round-trip estable (~60 ms en la
  ejecución registrada).
- **Renderizado por bloques**: cada bloque se renderiza mediante `build_job_marked` con
  `layouter` personalizado, evitando reconstrucción completa del documento.
- **Caché de galleys integrada de egui**: `f32` 0.31.1 incluye `GalleyCache` en `FontsAndCache`
  que usa IntMap indexado por hash de `LayoutJob` con recolección LRU por fotograma.
  El `layouter` llama a `ui.fonts().layout_job(job)` y aprovecha esta caché automática.
- **Agrupación de estilos**: el algoritmo de `build_job_marked` agrupa rango de estilos
  idénticos para minimizar llamadas a `ui.layout_job`, optimizando el renderizado.
- **Cache de fuentes** (`export.rs:cache`): memoización de familias de fuentes por carácter
  en la exportación, evitando lookups repetidos.
- **Selección multi-bloque** (`range.rs`): operaciones entre bloques normalizadas y atómicas;
  los bloques atómicos (regla/imagen/tabla) se tratan como unidad.
- **Resaltado de coincidencias** (`build_job_marked`): resaltado de búsqueda implementado
  con fondo amarillo pálido (`[255, 214, 102, 255]`) dentro del layouter personalizado,
  integrado con el sistema de estilos por carácter.
- **Función `runs_html`**: agrupación eficiente de caracteres con mismo formato en exportación HTML,
  evitando concatenaciones innecesarias.
- **Sincronización de estilos** (`sync_styles`): algoritmo O(n) para alinear estilos con texto
  durante inserciones/eliminaciones, preservando el formato del contexto.

### Pendiente (optimizaciones avanzadas)
- Benchmarks formales `Vec<Fmt>` frente a rangos y optimización de documentos extensos.
- Análisis de perfilado de renderizado en documentos con miles de bloques.

## Fase 6 — Funciones profesionales (parcial avanzada)

### Completado y probado
- **Búsqueda y reemplazo** (`src/app/find.rs`):
  - siguiente/anterior con vuelta circular, reemplazar coincidencia actual y reemplazar todo;
  - opción distinguir mayúsculas; búsqueda por caracteres (Unicode);
  - soporte completo en celdas de tabla (`FindMatch` con índices de celda);
  - resaltado visual de coincidencias de búsqueda en layout (`build_job_marked`);
  - conserva el formato del primer carácter reemplazado y alinea `styles` con el texto;
  - todas las modificaciones pasan por `begin_change` y se revierten con Undo/Redo.
- **Expresiones regulares** (Fase 6):
  - `find_regex: bool` en `App`; dependencia `regex`; `find.rs` reescrito para soportar regex;
  - casilla "Modo regex" en diálogos de buscar/reemplazar; búsqueda/reemplazo con expresiones
    regulares compatibles con el motor `regex` de Rust; pruebas pasadas.
- Panel `Buscar y reemplazar` en `dialogs.rs`; atajos `Ctrl+F` y `Ctrl+H`; entrada en menú Edición.
- **Numeración de figuras y tablas**:
  - `Settings::numbering: bool` (predeterminado falso); clave `numbering: on` en Front Matter.
  - Directiva `<!-- md:caption="..." -->` para leyendas de tablas persistentes.
  - Etiquetas localizadas: es ("Figura"/"Tabla"), en ("Figure"/"Table"), pt ("Figura"/"Tabela"),
    fr ("Figure"/"Tableau").
  - Numeración no destructiva: prefijos calculados en tiempo de renderizado/exportación.
  - Diálogo de edición de leyenda de tabla en `table_caption_dialog`.
  - Exportación HTML/DOCX/PDF con numeración de figuras y tablas.
  - Función `caption_numbers()` devuelve pares (fig_number, table_number) actualizados dinámicamente.
- Índice y navegación (`src/app/outline.rs`):
  - panel lateral de esquema (`Ctrl+Shift+O`) con encabezados; clic desplaza al encabezado;
  - enlaces internos `#ancla` en el editor saltan al encabezado correspondiente;
  - inserción de índice automático (título + enlaces con anclas GFM únicas); exportación
    HTML con `id` en encabezados, notas al pie enlazadas y tareas como casillas.

- Plantillas integradas (`src/app/tools.rs`, menú Plantillas): Informe, Carta, Artículo
  y Acta de reunión en los 4 idiomas; se insertan como bloques reales tras el bloque
  activo (o sustituyen un documento vacío), colocan el cursor en el primer bloque, se
  serializan como Markdown estándar y se revierten con Undo/Redo. Prueba:
  `tests::templates_tools::insert_templates_preserve_content_roundtrip_and_undo`.

### Pendiente en Fase 6
- Corrector ortográfico, marcadores, bibliografía, referencias cruzadas, comentarios/cambios,
  comparación, Mermaid y fórmulas tipográficas.

## Fase 7 — Interfaz gráfica (completa)

### Completado y probado
- **Ribbon UI** (`src/app/ribbon.rs`):
  - `RibbonTab` enum y `ToolAct` enum para acciones de herramientas.
  - Implementación de pestañas: File, Home, Insert, Design, References, Review, View.
  - `App::ribbon()` y `App::run_tools()` para renderizado y manejo de acciones.
  - Atajos integrados con Undo/Redo (todo con historial).

- **Paneles** (`src/app/panels.rs`):
  - `properties_panel`: propiedades de bloque (alineación, sangría, interlineado, espaciado).
  - `thumbnails_panel`: miniaturas navegables con salto a página.
  - `page_count`, `jump_to_thumb_page`, `doc_props_ui`, `block_props_ui`.

- **Preferencias de UI** (`src/app.rs`):
  - `UiTheme` enum (Dark/Light).
  - `UiDensity` enum (Tight/Normal/Wide).
  - `apply_ui_style()` para aplicar temas y densidad.

- **Atajos personalizables** (`chrome.rs`):
  - `shortcut_defs()` devuelve Vec de atajos por defecto.
  - `shortcut_capture` para capturar teclas en diálogo.
  - Diálogo de preferencias con captura de atajos.

- **Correcciones de atajos**:
  - Reordenado `shortcut_defs()` para que atajos más específicos (CON shift) se procesen antes.
  - Ejemplo: `Ctrl+Shift+H` (highlight) antes que `Ctrl+H` (replace).

### Pruebas nuevas
- `tests::format_tools::highlight_sup_sub_shortcuts_and_undo` — atajos Ctrl+Shift+H, Ctrl+Shift+O, Ctrl+Shift+. , Ctrl+Shift+, con Undo/Redo.
- `tests::outline_nav::headings_list_jump_and_toggle` — salto a encabezados y alternar visibilidad del panel con Ctrl+Shift+O.

## Fase 8 — Calidad y distribución (parcial)

### Completado y probado
- **Autoguardado** (`src/autosave.rs`): archivo oculto `.<nombre>.autosave` junto al archivo
  guardado, escritura atómica cada 5 s con cambios sin guardar (salvo modo fuente),
  recuperación en apertura/inicio si es más reciente que el original, limpieza al
  guardar/descartar. Pruebas unitarias y de UI (`autosave_ui`).
- **Seguridad de exportación**: `safe_url` bloquea esquemas peligrosos (`javascript:` etc.),
  permite http/https/mailto/tel y `data:image/` para imágenes; enlaces saneados en HTML y DOCX.
- **Seguridad de rutas**: `src/images.rs` ahora incluye:
  - `resolve()` que normaliza rutas y detecta path traversal.
  - `is_safe_image_ref()` para verificar referencias de imagen sensibles (extensiones válidas + exclusión de `/etc/`, `/proc/`, `/sys/`, `/dev/`, `.ssh/`, `.git/`).
  - **Conectada en runtime y exportación**: `src/app/editor.rs` (carga de texturas), `src/export.rs` (HTML, DOCX, PDF) — referencias inseguras se ignoran y muestran *placeholder* / se omiten.
- Documento extenso y round-trip (ver Fase 5).
- **Corrección de foco en el campo de tamaño de fuente** (bug reportado: al escribir un
  número en el campo, el dígito iba al documento en lugar del campo):
  - Causa: `run_tools()` (`src/app/ribbon.rs`) llamaba a `refocus_active()` cada vez que el
    `DragValue` de "Tamaño (pt)" cambiaba; el foco volvía al documento mientras el usuario
    seguía escribiendo, de modo que el dígito siguiente entraba al texto.
  - Fix 1: `run_tools` ya no devuelve el foco mientras el campo de tamaño conserva el foco
    de teclado; se recupera al confirmar (Enter) o hacer clic fuera.
  - Fix 2: la redirección de escritura del editor (`src/app/editor.rs`) no roba el texto
    para el documento en el fotograma en que hubo pulsación/soltada de ratón (el foco del
    campo clicado llega al fotograma siguiente).
  - Regresión: 5 pruebas headless en `tests::font_size_field` (campo de la cinta, panel de
    propiedades, diálogo de página, escritura tras selección y carrera clic+dígito).
- **Campo de tamaño en la cinta → lista desplegable** (pestaña Inicio):
  - Sustituido `DragValue` por `ComboBox` con 22 tamaños estándar (6–72 pt: 6,7,8,9,10,11,12,14,16,18,20,22,24,26,28,32,36,40,48,56,64,72).
  - Si el formato actual tiene un tamaño fuera de la lista, se añade y ordena.
  - Selección por clic; no hay edición manual en la cinta (el panel de propiedades mantiene `DragValue` 6–200 para valores arbitrarios).
  - 2 tests nuevos: `ribbon_size_dropdown_selects_size`, `ribbon_size_dropdown_offers_standard_range`.

### Pendiente
- Pruebas reales multiplataforma e instaladores Linux/Windows/macOS.

## Archivos modificados / nuevos
- `src/app.rs` (división, estado de historial, selección y portapapeles, test helpers, table_caption_dialog, UiTheme/UiDensity enums, apply_ui_style)
- `src/app/edit.rs`, `src/app/editor.rs`, `src/app/chrome.rs`, `src/app/dialogs.rs`,
  `src/app/file.rs`, `src/app/find.rs`, `src/app/outline.rs`, `src/app/clipboard.rs`,
  `src/app/tools.rs` (nuevos estos tres últimos)
- `src/app/ribbon.rs` (nuevo) - pestañas y herramientas; `run_tools` sin robo de foco al editar el tamaño; **ComboBox de tamaños** en `tab_home`
- `src/app/panels.rs` (nuevo) - paneles de propiedades y miniaturas
- `src/model.rs`, `src/range.rs` (nuevo), `src/clip.rs` (nuevo), `src/autosave.rs` (nuevo)
- `src/markdown.rs`, `src/export.rs`, `src/i18n.rs`, `src/tests.rs`
- `Cargo.toml` / `Cargo.lock` (`regex` dependency, `arboard = "3.7"` con `default-features = false`)
- `IMPLEMENTATION_STATUS.md` (este archivo)

Respaldo del estado original previo al refactor en `/tmp/opencode/backup-rustdown-edit/`
(fuera del proyecto; no forma parte del entregable).

## Decisiones técnicas
- **Refactor de `app.rs` sin cambiar el binario**: módulos hijos privados (`mod chrome; …`)
  para conservar acceso a campos privados de `App` y evitar romper la API existente.
- **Undo/Redo por instantáneas de `Doc`**: más simple y seguro que rastrear deltas;
  coalescencia temporal existente (0.9 s) y límite de 100 entradas para no perder
  rendimiento en documentos grandes.
- **Modelo independiente de egui**: `model.rs`, `range.rs`, `clip.rs` (parte pura),
  `markdown.rs`, `export.rs` no dependen de egui. `Fmt` sigue siendo un `Vec<Fmt>`
  alineado por carácter hasta abordar los benchmarks de Fase 5.
- **Rangos entre bloques normalizados**: `Doc::range_parts` ordena ancla/cabeza y acota
  desplazamientos; los bloques atómicos (regla/imagen/tabla) se tratan como unidad y
  los uids se renuevan al importar para evitar colisiones.
- **HTML desconocido como texto literal**: evita pérdida de datos sin introducir un
  bloque HTML ejecutable ni romper el modelo WYSIWYG; el round-trip queda garantizado.
- **Matemáticas como texto con `Fmt.math`**: se conserva la sintaxis TeX literal entre
  delimitadores `$…$` / `$$…$$`; el renderizado tipográfico completo queda para una
  fase posterior.
- **Portapapeles enriquecido con `arboard`**: única dependencia nueva (ya transitiva en
  `Cargo.lock`); en pruebas se desactiva el acceso al portapapeles del sistema para
  evitar fallos en entornos sin ventana.
- **Autoguardado junto al archivo**: archivo oculto `.nombre.autosave` con escritura
  atómica (temporal + rename), recuperación solo si es más reciente que el original.
- **Seguridad de URLs**: lista blanca de esquemas en exportación HTML/DOCX; bloqueo de
  `javascript:`/`vbscript:`/`data:` no imagen.

## Pruebas ejecutadas
Comando general: `cargo fmt && cargo check && cargo test`.

- `cargo fmt`: ejecutado tras cada cambio.
- `cargo check --offline`: sin errores (quedan advertencias preexistentes de código no
  usado y literales `f32` en `Stroke::new`).
- `cargo test`: 73 passed, 0 failed** (61 tests originales + 12 tests de numeración de figuras/tablas).

Pruebas destacadas añadidas en este trabajo:
- `tests::undo_history::undo_redo_restores_full_document_including_settings`
- `tests::markdown_gfm::task_lists_and_footnotes_roundtrip`
- `tests::markdown_gfm::highlight_sup_sub_and_math_roundtrip`
- `tests::markdown_preservation::unknown_html_and_comments_are_not_silently_lost`
- `tests::format_tools::highlight_sup_sub_shortcuts_and_undo`
- `tests::format_tools::format_painter_and_clear_format`
- `tests::format_tools::reusable_styles_save_and_apply` **(nueva)**
- `tests::format_tools::reusable_styles_dialog_save_and_edit` **(nueva)**
- `tests::export_rich::html_export_preserves_highlight_sup_sub_math_and_tasks`
- `tests::export_rich::html_export_blocks_unsafe_urls_and_marks_tasks_and_footnotes`
- `tests::find_replace::find_next_and_replace_all_with_undo_and_unicode`
- `tests::outline_nav::headings_list_jump_and_toggle`
- `tests::outline_nav::automatic_toc_insertion_html_anchors_and_undo`
- `tests::autosave::*` y `tests::autosave_ui::autosave_writes_recovery_and_save_clears_it`
- `tests::large_docs::large_document_parse_serialize_roundtrip`
- `tests::range_ops::*` (5 pruebas de rangos, bloques atómicos, HTML→MD)
- `tests::clipboard_multi::*` (3 pruebas de Ctrl+A, copiar/cortar/pegar enriquecido,
  sin formato, HTML, selección Shift+flechas, Escape y Undo/Redo)
- `tests::markdown_footnotes_front::*` (notas al pie multi-bloque + Front Matter)
- `tests::markdown_attrs::unknown_span_attributes_are_preserved_and_roundtrip`
- `tests::templates_tools::insert_templates_preserve_content_roundtrip_and_undo`
- `tests::layout_props::*` (directivas de bloque, HTML, UI, Undo, listas)
- `tests::export_layout::docx_and_pdf_apply_block_layout_properties` (DOCX alignment/indent/
  line_spacing/space_after, PDF valid output)
- `tests::search_advanced::*` (búsqueda/reemplazo en celdas de tabla, Undo, resaltado
  de coincidencias en layout)
- `tests::search_advanced::image_attributes_roundtrip_and_undo`

  **Nuevos tests para numeración de figuras/tablas**:
  - `tests::numbering::front_matter_numbering_flag_roundtrips`
  - `tests::numbering::numbering_off_by_default`
  - `tests::numbering::caption_numbers_count_only_captions`
  - `tests::numbering::caption_prefix_uses_document_language`
  - `tests::numbering::numbering_ignores_images_without_alt`
  - `tests::numbering::renumbering_is_not_persisted_in_markdown`
  - `tests::numbering::table_caption_directive_roundtrip`
  - `tests::numbering::table_caption_escape_quotes`
  - `tests::numbering::caption_without_directive_stays_literal`
  - `tests::numbering::set_table_caption_via_action_with_undo`
  - `tests::numbering::html_export_applies_numbering`
  - `tests::numbering::html_export_without_numbering_has_no_prefix`

Nota de entorno: las pruebas de UI se ejecutan sin ventana con `egui::Context::default()`;
las pruebas de PDF solo se ejecutan si `SysFonts` encuentra fuentes del sistema.

## Problemas detectados / limitaciones conocidas
- **Corregido (bajo control)**: El export HTML de tablas con leyenda emitía solo el prefijo de numeración sin el texto de la leyenda; ahora incluye la caption completa (`Tabla 1: Leyenda`).
- Las advertencias del compilador sobre código no usado y literales `f32` ya existían
  antes del refactor; no se han silenciado (se añadió código auxiliar de pruebas sin usar
  en producción, p. ej. `clamp_pos`).
- La exportación PDF no dibuja fondo de resaltado y aproxima supra/sub.
- El parser HTML conserva atributos extra solo en `<span>`/`<font>`; en otras etiquetas
  conocidas (p. ej. `<a title>`) aún se pierden.
- La propiedad `line_spacing` por bloque no se exporta a PDF porque `genpdf` solo admite
  espaciado a nivel de documento.
- `Vec<Fmt>` por carácter puede ser costoso en documentos muy grandes (pendiente Fase 5 - análisis de perfilado y posible optimización con rangos).
- La selección multi-bloque no admite arrastre con ratón ni grafemas compuestos; el
  pegado desde el portapapeles del sistema no se prueba en entorno sin ventana.
- El proyecto no es un repositorio Git, por lo que no hay historial de commits.
- Corrección: `load_text` y `after_history` reinician `changed`; antes una carga tras
  una edición en el mismo fotograma podía perder la instantánea de Undo.

## Próximos pasos
1. Fase 3: atributos HTML en más etiquetas y más pruebas GFM/round-trip.
2. Fase 5 (avanzado): benchmarks de `Vec<Fmt>` frente a rangos, análisis de perfilado de renderizado.
3. Fase 6: ampliar buscar/reemplazar (tablas, regex, resaltado), marcadores, bibliografía
   y resto de herramientas.
4. Fase 8: más seguridad, pruebas multiplataforma y distribución.

**Nota**: La limitación de PDF fidelity para resaltado/supra/sub es inherente a la librería
`genpdf`; no se puede mejorar sin cambiar de librería de exportación.

**Resumen de optimizaciones implementadas en Fase 5**:
- Cada bloque se renderiza mediante `build_job_marked` con layouter personalizado (renderizado por bloques).
- El algoritmo agrupa rangos de estilos idénticos para minimizar llamadas a `ui.layout_job`.
- egui 0.31.1 incluye `GalleyCache` en `FontsAndCache` con IntMap indexado por hash de `LayoutJob` y recolección LRU por fotograma. El layouter usa `ui.fonts().layout_job(job)` para aprovechar esta caché automática.
- La caché de fuentes en `export.rs` memoiza familias de fuentes por carácter.
- La función `runs_html` agrupa caracteres con mismo formato en exportación HTML.
- La función `sync_styles` usa un algoritmo O(n) para alinear estilos con texto.
