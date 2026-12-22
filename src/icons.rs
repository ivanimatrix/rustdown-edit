//! Iconos de la interfaz basados en Bootstrap Icons (MIT).
//!
//! La fuente se incrusta en `assets/fonts/bootstrap-icons.ttf` y se añade como
//! primera fuente de respaldo de la interfaz en `egui_fonts.rs`. Cada constante
//! es el carácter del glifo correspondiente en el área de uso privado (PUA).

/// Nuevo documento.
pub const NEW: &str = "\u{f37d}";
/// Abrir archivo.
pub const OPEN: &str = "\u{f3d8}";
/// Guardar.
pub const SAVE: &str = "\u{f7d8}";
/// Guardar como.
pub const SAVE_AS: &str = "\u{f4ca}";
/// Exportar.
pub const EXPORT: &str = "\u{f1c6}";
/// Buscar actualizaciones / refrescar.
pub const UPDATE: &str = "\u{f130}";
/// Salir.
pub const QUIT: &str = "\u{f1c3}";
/// Preferencias.
pub const SETTINGS: &str = "\u{f3e5}";
/// Cambiar a tema claro.
pub const THEME_LIGHT: &str = "\u{f5a2}";
/// Cambiar a tema oscuro.
pub const THEME_DARK: &str = "\u{f496}";
/// Navegador / panel de esquema.
pub const NAVIGATOR: &str = "\u{f474}";
/// Insertar índice.
pub const TOC: &str = "\u{f475}";
/// Acercar.
pub const ZOOM_IN: &str = "\u{f62c}";
/// Alejar.
pub const ZOOM_OUT: &str = "\u{f62d}";
/// Restablecer zoom.
pub const ZOOM_RESET: &str = "\u{f117}";
/// Cerrar / quitar.
pub const CLOSE: &str = "\u{f659}";
/// Contraer panel izquierdo.
pub const COLLAPSE_LEFT: &str = "\u{f27f}";
/// Contraer panel derecho.
pub const COLLAPSE_RIGHT: &str = "\u{f280}";
/// Confirmar / aplicado.
pub const CHECK: &str = "\u{f633}";
/// Casilla marcada.
pub const CHECK_SQUARE: &str = "\u{f26d}";
/// Casilla sin marcar.
pub const SQUARE: &str = "\u{f584}";
/// Añadir / insertar.
pub const PLUS: &str = "\u{f64d}";
/// Lista con viñetas.
pub const BULLET: &str = "\u{f478}";
/// Lista numerada.
pub const NUMBERED: &str = "\u{f475}";
/// Cita.
pub const QUOTE: &str = "\u{f6b0}";
/// Código en línea.
pub const CODE: &str = "\u{f2c6}";
/// Bloque de código.
pub const CODE_BLOCK: &str = "\u{f2c7}";
/// Enlace.
pub const LINK: &str = "\u{f470}";
/// Buscar.
pub const FIND: &str = "\u{f52a}";
/// Más opciones.
pub const MORE: &str = "\u{f5d4}";
/// Imagen.
pub const IMAGE: &str = "\u{f42a}";
/// Tabla.
pub const TABLE: &str = "\u{f5aa}";
/// Línea horizontal.
pub const RULE: &str = "\u{f426}";
/// Plantillas.
pub const TEMPLATES: &str = "\u{f3c2}";
/// Configurar página.
pub const PAGE_SETUP: &str = "\u{f523}";
/// Cabecera de página.
pub const HEADER: &str = "\u{f1b2}";
/// Pie de página.
pub const FOOTER: &str = "\u{f1aa}";
/// Editar.
pub const EDIT: &str = "\u{f4cb}";
/// Editar con pencil-square (detalles / guardar como).
pub const EDIT_SQUARE: &str = "\u{f4ca}";
/// Eliminar.
pub const DELETE: &str = "\u{f5de}";
/// Aplicar.
pub const APPLY: &str = CHECK;
/// Cancelar.
pub const CANCEL: &str = CLOSE;
/// Insertar.
pub const INSERT: &str = PLUS;
/// Anterior.
pub const FIND_PREV: &str = "\u{f286}";
/// Siguiente.
pub const FIND_NEXT: &str = "\u{f282}";
/// Reemplazar.
pub const REPLACE: &str = "\u{f12b}";
/// Reemplazar todo.
pub const REPLACE_ALL: &str = "\u{f130}";
/// Quitar color.
pub const NO_COLOR: &str = "\u{f6b6}";
/// Resaltar.
pub const HIGHLIGHT: &str = "\u{f7f8}";
/// Superíndice.
pub const SUPERSCRIPT: &str = "\u{f849}";
/// Subíndice.
pub const SUBSCRIPT: &str = "\u{f848}";
/// Fórmula / matemáticas.
pub const MATH: &str = "\u{f1e0}";
/// Copiar formato.
pub const COPY_FORMAT: &str = "\u{f1d8}";
/// Pegar formato.
pub const PASTE_FORMAT: &str = "\u{f28b}";
/// Borrar formato.
pub const CLEAR_FORMAT: &str = "\u{f331}";
/// Aumentar sangría.
pub const INDENT: &str = "\u{f7fe}";
/// Disminuir sangría.
pub const OUTDENT: &str = "\u{f823}";
/// Deshacer.
pub const UNDO: &str = "\u{f117}";
/// Rehacer.
pub const REDO: &str = "\u{f116}";
/// Alinear a la izquierda.
pub const ALIGN_LEFT: &str = "\u{f5c7}";
/// Centrar.
pub const ALIGN_CENTER: &str = "\u{f5c4}";
/// Alinear a la derecha.
pub const ALIGN_RIGHT: &str = "\u{f5c9}";
/// Alineación (etiqueta de sección).
pub const ALIGN: &str = "\u{f44b}";
/// Interlineado.
pub const LINE_SPACING: &str = "\u{f698}";
/// Estilos reutilizables.
pub const STYLES: &str = "\u{f589}";
/// Editar estilo.
pub const STYLE_EDIT: &str = "\u{f4cb}";
/// Guardar estilo.
pub const STYLE_SAVE: &str = "\u{f7d8}";
/// Editar imagen.
pub const IMAGE_EDIT: &str = EDIT_SQUARE;
/// Leyenda de tabla.
pub const TABLE_CAPTION: &str = "\u{f228}";
/// Atajos de teclado.
pub const SHORTCUTS: &str = "\u{f451}";
/// Apariencia.
pub const APPEARANCE: &str = "\u{f4b1}";
/// Cambiar atajo.
pub const SHORTCUT_CHANGE: &str = SHORTCUTS;
/// Restablecer atajos.
pub const SHORTCUT_RESET: &str = UNDO;
/// Abrir página de descarga.
pub const UPDATE_OPEN: &str = "\u{f1c5}";
/// Buscar actualizaciones de nuevo.
pub const UPDATE_AGAIN: &str = UPDATE;
/// Cerrar diálogo de actualizaciones.
pub const UPDATE_CLOSE: &str = CLOSE;
/// Quitar enlace.
pub const REMOVE_LINK: &str = "\u{f623}";
/// Descartar cambios.
pub const DISCARD: &str = DELETE;
/// PDF.
pub const FILE_PDF: &str = "\u{f756}";
/// HTML.
pub const FILE_HTML: &str = "\u{f749}";
/// Word (.docx).
pub const FILE_DOCX: &str = "\u{f745}";
/// Texto plano.
pub const FILE_TXT: &str = "\u{f766}";
/// Markdown.
pub const FILE_MD: &str = "\u{f750}";
/// Insertar fila encima.
pub const ROW_ABOVE: &str = "\u{f115}";
/// Insertar fila debajo.
pub const ROW_BELOW: &str = "\u{f112}";
/// Duplicar fila.
pub const ROW_DUP: &str = "\u{f759}";
/// Insertar columna a la izquierda.
pub const COL_LEFT: &str = "\u{f113}";
/// Insertar columna a la derecha.
pub const COL_RIGHT: &str = "\u{f114}";
/// Subir fila.
pub const MOVE_UP: &str = "\u{f148}";
/// Bajar fila.
pub const MOVE_DOWN: &str = "\u{f128}";
/// Mover columna a la izquierda.
pub const MOVE_LEFT: &str = "\u{f12f}";
/// Mover columna a la derecha.
pub const MOVE_RIGHT: &str = "\u{f138}";
/// Eliminar fila.
pub const DELETE_ROW: &str = DELETE;
/// Eliminar columna.
pub const DELETE_COL: &str = DELETE;
/// Eliminar tabla.
pub const DELETE_TABLE: &str = DELETE;
/// Vaciar celda.
pub const CLEAR_CELL: &str = "\u{f629}";
/// Orden ascendente.
pub const SORT_ASC: &str = "\u{f571}";
/// Orden descendente.
pub const SORT_DESC: &str = "\u{f573}";
/// Pestaña Archivo.
pub const TAB_FILE: &str = "\u{f38b}";
/// Pestaña Inicio.
pub const TAB_HOME: &str = "\u{f425}";
/// Pestaña Insertar.
pub const TAB_INSERT: &str = "\u{f4fd}";
/// Pestaña Diseño.
pub const TAB_DESIGN: &str = "\u{f465}";
/// Pestaña Referencias.
pub const TAB_REFS: &str = "\u{f1a4}";
/// Pestaña Revisar.
pub const TAB_REVIEW: &str = "\u{f28b}";
/// Pestaña Vista.
pub const TAB_VIEW: &str = "\u{f341}";
/// Párrafo.
pub const PARAGRAPH: &str = "\u{f4b4}";
/// Título / encabezado.
pub const HEADING: &str = "\u{f5f1}";
/// Plantilla de informe.
pub const TEMPLATE_REPORT: &str = "\u{f35a}";
/// Plantilla de carta.
pub const TEMPLATE_LETTER: &str = "\u{f32f}";
/// Plantilla de artículo.
pub const TEMPLATE_ARTICLE: &str = "\u{f383}";
/// Plantilla de acta.
pub const TEMPLATE_MINUTES: &str = "\u{f28c}";
/// Distribución minimalista.
pub const LAYOUT_MINIMAL: &str = "\u{f464}";
/// Distribución equilibrada.
pub const LAYOUT_BALANCED: &str = "\u{f465}";
/// Distribución con cinta clásica.
pub const LAYOUT_CLASSIC: &str = "\u{f6d2}";
/// Densidad compacta.
pub const DENSITY_COMPACT: &str = "\u{f149}";
/// Densidad equilibrada.
pub const DENSITY_BALANCED: &str = "\u{f3f4}";
/// Densidad cómoda.
pub const DENSITY_RELAXED: &str = "\u{f14a}";
/// Modo página (documento paginado).
pub const PAGE: &str = "\u{f392}";
/// Modo web (HTML).
pub const WEB: &str = "\u{f3ee}";
/// Orientación vertical.
pub const PORTRAIT: &str = "\u{f5ae}";
/// Orientación horizontal.
pub const LANDSCAPE: &str = "\u{f5ad}";
/// Escala / tamaño proporcional.
pub const SCALE: &str = "\u{f150}";

/// Combina un icono con una etiqueta de texto.
pub fn with_label(icon: &str, label: &str) -> String {
    format!("{icon} {label}")
}
