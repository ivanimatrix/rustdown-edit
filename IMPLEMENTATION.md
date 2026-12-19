# IMPLEMENTACIÓN INTEGRAL DE RUSTDOWN-EDIT

Actúa como arquitecto de software y desarrollador senior especializado en Rust, egui/eframe, editores de texto y procesamiento Markdown.

Tu objetivo es evolucionar el proyecto rustdown-edit existente hasta convertirlo en un editor Markdown de escritorio profesional, con experiencia WYSIWYG comparable a Word y OnlyOffice, manteniendo Markdown como formato principal.

## 1. REGLAS FUNDAMENTALES

- Trabaja directamente sobre el código fuente existente.
- No reconstruyas el proyecto desde cero.
- Mantén Rust y egui/eframe.
- Markdown (.md) será siempre el formato principal y fuente de verdad.
- No implementes formatos binarios propietarios ni bases de datos para almacenar documentos.
- Mantén compatibilidad con CommonMark y GFM.
- Utiliza HTML y extensiones documentadas para características no soportadas por Markdown estándar.
- No pierdas contenido al abrir, editar o guardar documentos.
- Conserva las funcionalidades existentes.
- No introduzcas dependencias innecesarias.
- No realices refactorizaciones masivas sin justificación.
- Prioriza calidad, rendimiento, mantenibilidad y experiencia de usuario.
- No te limites a proponer modificaciones: implementa efectivamente las funcionalidades.

## 2. METODOLOGÍA DE TRABAJO

Primero inspecciona todo el proyecto y comprende su arquitectura, funcionalidades, dependencias y pruebas.

Trabaja en estas ocho fases, respetando sus dependencias:

### FASE 1. Arquitectura y consolidación
- Refactorizar app.rs y separar responsabilidades.
- Mejorar el modelo del documento.
- Centralizar operaciones de edición.
- Corregir Undo/Redo para contemplar el estado completo del documento.
- Mejorar identificadores y gestión del estado.
- Preparar pruebas de regresión.

### FASE 2. Motor de edición
- Implementar selección entre múltiples bloques.
- Mejorar cursor y navegación.
- Implementar operaciones sobre rangos.
- Mejorar copiar, cortar y pegar.
- Incorporar portapapeles enriquecido: texto, Markdown y HTML.
- Implementar pegar sin formato.
- Mejorar atajos de teclado.
- Garantizar compatibilidad Unicode y grafemas.

### FASE 3. Markdown
- Ampliar soporte CommonMark y GFM.
- Incorporar listas de tareas y notas al pie.
- Mejorar enlaces, imágenes y tablas.
- Mejorar HTML y Front Matter.
- Preservar contenido desconocido.
- Mejorar parser y serializador.
- Implementar pruebas round-trip.

### FASE 4. Formato y edición
- Incorporar resaltador, superíndice y subíndice.
- Copiar y limpiar formato.
- Mejorar alineación, sangrías, interlineado y espaciado.
- Incorporar estilos reutilizables. ✓ (dropdown con lista, botón guardar estilo actual, aplicar estilo con Undo/Redo)
- Ampliar formato de tablas y celdas. ✓ (búsqueda y reemplazo en celdas con FindMatch)
- Mejorar edición, recorte, alineación y leyendas de imágenes. ✓ (dialogo de edición con alt, caption, width_mm, height_mm, align, scale)

### FASE 5. Renderizado y rendimiento
- Implementar motor de layout.
- Mejorar paginación y saltos de página.
- Mejorar distribución de tablas e imágenes.
- Incorporar caché y renderizado incremental.
- Optimizar documentos extensos.
- Evaluar formato por rangos frente a Vec<Fmt>, utilizando benchmarks.

### FASE 6. Funciones profesionales
- Índice automático y navegación por encabezados.
- Buscar y reemplazar avanzado.
- Corrector ortográfico.
- Marcadores.
- Notas al pie y bibliografía.
- Referencias cruzadas.
- Numeración de figuras y tablas.
- Comentarios y control de cambios.
- Comparación de documentos.
- Plantillas.
- Diagramas Mermaid.
- Fórmulas matemáticas.

### FASE 7. Interfaz gráfica
- Organizar herramientas en pestañas: Archivo, Inicio, Insertar, Diseño, Referencias, Revisar y Vista.
- Incorporar paneles de navegación y propiedades.
- Incorporar miniaturas de páginas.
- Mejorar temas claro y oscuro.
- Permitir personalización de densidad, zoom y atajos.
- Mantener una interfaz moderna, coherente y configurable.

### FASE 8. Calidad y distribución
- Autoguardado y recuperación.
- Mejorar seguridad de HTML y rutas.
- Pruebas de carga y rendimiento.
- Pruebas multiplataforma.
- Generar instaladores Linux, Windows y macOS.
- Mejorar documentación y distribución.

## 3. REQUISITOS TÉCNICOS

- Mantener el modelo independiente de egui.
- Separar aplicación, editor, modelo, Markdown, renderizado y exportaciones.
- Toda operación de edición debe integrarse con Undo/Redo.
- Evitar reconstruir todo el documento cuando cambia un bloque.
- Preservar enlaces, imágenes, tablas, listas, código y metadatos.
- No eliminar contenido Markdown desconocido silenciosamente.
- Diferenciar funcionalidades Markdown estándar, extensiones y características visuales.
- Mantener exportaciones PDF, HTML, DOCX, TXT y Markdown.
- Evitar duplicación de lógica entre exportadores.
- No implementar características incompletas presentándolas como terminadas.

## 4. PRUEBAS OBLIGATORIAS

Después de cada modificación:

1. Ejecutar cargo fmt.
2. Ejecutar cargo check.
3. Ejecutar cargo test.
4. Ejecutar pruebas específicas de los módulos modificados.
5. Revisar advertencias y regresiones.

Ampliar las pruebas para cubrir Markdown, Unicode, selección múltiple, portapapeles, historial, tablas, imágenes, exportaciones y documentos grandes.

Utilizar pruebas de ida y vuelta para verificar que el contenido se conserva al parsear y serializar Markdown.

No considerar terminada una funcionalidad que no haya sido probada.

## 5. EJECUCIÓN AUTÓNOMA

No te detengas después de entregar un diagnóstico o una propuesta.

Realiza la auditoría inicial, define las tareas concretas y comienza a implementar el plan directamente sobre el proyecto.

Trabaja mediante cambios pequeños y coherentes, siguiendo el orden de dependencias.

No solicites autorización para cada archivo o modificación ordinaria.

Si una decisión técnica presenta varias alternativas, selecciona la más sencilla, mantenible y compatible con los objetivos del proyecto.

Si una funcionalidad requiere una decisión arquitectónica importante, documenta brevemente la decisión y continúa.

No avances sobre una fase con errores críticos o regresiones pendientes.

Si el entorno no permite ejecutar una prueba, indica expresamente la limitación y no declares esa prueba como exitosa.

## 6. CONTROL DE PROGRESO

Mantén un archivo IMPLEMENTATION_STATUS.md en la raíz del proyecto que contenga:

- Fases completadas.
- Tareas pendientes.
- Archivos modificados.
- Decisiones técnicas.
- Pruebas ejecutadas y resultados.
- Problemas detectados.
- Próximos pasos.

Actualízalo después de cada entrega importante.

No marques como completada una tarea parcialmente implementada.

## 7. RESULTADO FINAL

El resultado debe ser un rustdown-edit profesional, multiplataforma y eficiente, con:

- Experiencia WYSIWYG avanzada.
- Selección y edición de múltiples bloques.
- Portapapeles enriquecido.
- Formato avanzado.
- Tablas e imágenes completas.
- Renderizado y paginación consistentes.
- Navegación y herramientas profesionales.
- Diagramas y fórmulas.
- Exportaciones confiables.
- Compatibilidad Markdown.
- Protección contra pérdida de información.
- Buen rendimiento con documentos extensos.

**COMIENZA AHORA:** inspecciona el código fuente completo, identifica el estado real del proyecto, crea IMPLEMENTATION_STATUS.md y comienza la Fase 1. Continúa autónomamente con las siguientes fases hasta completar todo lo posible, sin detenerte después del análisis inicial.
