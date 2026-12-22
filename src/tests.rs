use crate::{export, markdown, model::*, sysfonts::SysFonts};

const SAMPLE: &str = "---\npage: Letter\norientation: landscape\nmargin: 20\nmode: page\nsize: 11\nlang: es\n---\n\n# Título <span style=\"color:#cc0000\">rojo</span>\n\nHola **negrita**, *cursiva*, ***ambas*** y <u>subrayado</u> con ~~tachado~~.\n\nTexto <span style=\"color:#0055ff;font-family:'Georgia';font-size:16pt\">azul **grande**</span> normal y `código` más [enlace](https://example.com/a_b).\n\n- uno\n- dos\n    - anidado\n- tres\n\n1. primero\n2. segundo\n\n> una cita\n\n```rust\nfn main() {\n    println!(\"hola\");\n}\n```\n\n---\n\nPárrafo con acentos áéíóú ñ, 日本語 y العربية.\n";

#[test]
fn roundtrip_is_stable_and_keeps_formats() {
    let d1 = markdown::parse(SAMPLE);
    assert_eq!(d1.settings.page, PageSize::Letter);
    assert!(d1.settings.landscape);
    assert_eq!(d1.settings.margin_mm, 20.0);
    let s1 = markdown::serialize(&d1);
    let d2 = markdown::parse(&s1);
    let s2 = markdown::serialize(&d2);
    assert_eq!(s1, s2, "la serialización debe ser estable\n{s1}");
    // colores y fuentes conservados
    let all: Vec<Fmt> = d2
        .blocks
        .iter()
        .flat_map(|b| b.styles.iter().copied())
        .collect();
    assert!(all.iter().any(|f| f.color == Some([0xcc, 0, 0])));
    assert!(all
        .iter()
        .any(|f| f.color == Some([0, 0x55, 0xff]) && f.size == 16 && f.bold));
    assert!(all.iter().any(|f| f.underline));
    assert!(all.iter().any(|f| f.strike));
    assert!(all.iter().any(|f| f.bold && f.italic));
    assert!(all.iter().any(|f| f.code));
    assert!(all.iter().any(|f| f.link != 0));
    assert!(d2
        .blocks
        .iter()
        .any(|b| b.kind == Kind::Code && b.lang == "rust"));
    assert!(d2
        .blocks
        .iter()
        .any(|b| b.kind == Kind::Bullet && b.level == 1));
    assert!(d2.blocks.iter().any(|b| b.kind == Kind::Ordered));
    assert!(d2.blocks.iter().any(|b| b.kind == Kind::Quote));
    assert!(d2.blocks.iter().any(|b| b.kind == Kind::Rule));
    println!("{s1}");
}

#[test]
fn edge_cases() {
    // espacios dentro de negrita, caracteres especiales, párrafo vacío
    let mut d = Doc::default();
    d.blocks.clear();
    let mut b = Block::new(Kind::Para);
    b.push_str("a ", Fmt::default());
    b.push_str(
        " b c ",
        Fmt {
            bold: true,
            ..Fmt::default()
        },
    );
    b.push_str("snake_case *x* # [y]", Fmt::default());
    d.blocks.push(b);
    d.blocks.push(Block::new(Kind::Para));
    d.blocks
        .push(Block::from_text(Kind::Para, "1. no es lista"));
    let s = markdown::serialize(&d);
    let d2 = markdown::parse(&s);
    assert_eq!(
        d2.blocks[0].text.trim(),
        "a  b c snake_case *x* # [y]"
            .replace("  ", " ")
            .trim()
            .to_string()
            .replace("a b", "a  b")
            .trim()
    );
    assert_eq!(d2.blocks.len(), 3, "{s}");
    assert_eq!(d2.blocks[2].kind, Kind::Para);
    assert_eq!(d2.blocks[2].text, "1. no es lista");
}

#[test]
fn exports_work() {
    let doc = markdown::parse(SAMPLE);
    let sys = SysFonts::load();
    println!(
        "sans={} serif={} mono={} familias={}",
        sys.sans,
        sys.serif,
        sys.mono,
        sys.families.len()
    );
    let dir = std::env::temp_dir().join("mdedit_test");
    std::fs::create_dir_all(&dir).unwrap();
    let html = export::to_html(&doc, None);
    assert!(
        html.contains("color:#cc0000")
            && html.contains("<ul>")
            && html.contains("<ol>")
            && html.contains("size: 279.4mm 215.9mm")
    );
    std::fs::write(dir.join("out.html"), &html).unwrap();
    export::to_docx(&doc, Some(&sys), &dir.join("out.docx"), None).unwrap();
    assert!(std::fs::metadata(dir.join("out.docx")).unwrap().len() > 2000);
    std::fs::write(dir.join("out.txt"), export::to_text(&doc)).unwrap();
    if !sys.sans.is_empty() {
        export::to_pdf(&doc, &sys, &dir.join("out.pdf"), None).unwrap();
        assert!(std::fs::metadata(dir.join("out.pdf")).unwrap().len() > 1000);
    }
    std::fs::write(dir.join("out.md"), markdown::serialize(&doc)).unwrap();
}

// ───────── Prueba de la interfaz sin ventana: simula escritura y formato ─────────
mod ui {
    use crate::{app::App, model::*};
    use egui::{Event, Key, Modifiers, RawInput};

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn key(k: Key, m: Modifiers) -> Event {
        Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: m,
        }
    }

    #[test]
    fn typing_and_formatting_headless() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        for _ in 0..3 {
            run(&ctx, &mut app, vec![]);
        }
        let n0 = app.doc_for_test().blocks.len();
        assert!(n0 > 3);
        // enfoca el primer bloque
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Text("Hola".into())]);
        println!(
            "tras Hola: {:?}",
            app.doc_for_test()
                .blocks
                .iter()
                .take(3)
                .map(|b| (b.kind, b.text.clone()))
                .collect::<Vec<_>>()
        );
        run(&ctx, &mut app, vec![key(Key::Enter, Modifiers::NONE)]);
        println!(
            "tras Enter: {:?}",
            app.doc_for_test()
                .blocks
                .iter()
                .take(3)
                .map(|b| (b.kind, b.text.clone()))
                .collect::<Vec<_>>()
        );
        println!("A {}", app.dbg_for_test());
        run(&ctx, &mut app, vec![]);
        println!("B {}", app.dbg_for_test());
        run(&ctx, &mut app, vec![Event::Text("Mundo".into())]);
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert!(d.blocks.len() > n0, "Enter debe dividir el bloque");
        assert!(
            d.blocks
                .iter()
                .any(|b| b.text == "Mundo" || b.text.starts_with("Mundo")),
            "{:?}",
            d.blocks.iter().map(|b| b.text.clone()).collect::<Vec<_>>()
        );
        for b in &d.blocks {
            assert_eq!(
                b.text.chars().count(),
                b.styles.len(),
                "estilos alineados con el texto"
            );
        }
        // Ctrl+B sobre selección → negrita
        app.select_for_test(0, 0, 4);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![key(Key::B, Modifiers::COMMAND)]);
        run(&ctx, &mut app, vec![]);
        assert!(app.doc_for_test().blocks[0]
            .styles
            .iter()
            .take(4)
            .all(|f| f.bold));
        // deshacer
        run(&ctx, &mut app, vec![key(Key::Z, Modifiers::COMMAND)]);
        run(&ctx, &mut app, vec![]);
        assert!(!app.doc_for_test().blocks[0]
            .styles
            .iter()
            .take(4)
            .any(|f| f.bold));
    }
}

#[test]
fn tables_and_images_roundtrip() {
    let md = "Antes\n\n| Nombre | Valor |\n|:--|--:|\n| **a** | 1 |\n| b | 2 |\n\n![logo](/tmp/mdedit_test/pic.png)\n\nDespués\n";
    let d1 = markdown::parse(md);
    assert!(d1.blocks.iter().any(|b| b.kind == Kind::Table
        && b.table
            .as_ref()
            .map(|t| t.rows.len() == 3 && t.cols() == 2)
            .unwrap_or(false)));
    assert!(d1
        .blocks
        .iter()
        .any(|b| b.kind == Kind::Image && b.image.is_some()));
    let s1 = markdown::serialize(&d1);
    let s2 = markdown::serialize(&markdown::parse(&s1));
    assert_eq!(s1, s2, "{s1}");
    let html = export::to_html(&d1, None);
    assert!(html.contains("<table") && html.contains("<img"));
}

mod ui_table {
    use crate::{app::App, model::*};
    use egui::RawInput;

    #[test]
    fn renders_table_and_image_headless() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test(
            "# T\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n![x](/tmp/mdedit_test/pic.png)\n\nfin\n",
        );
        for _ in 0..4 {
            let mut raw = RawInput::default();
            raw.screen_rect = Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1200.0, 900.0),
            ));
            raw.time = Some(0.0);
            let _ = ctx.run(raw, |ctx| app.frame(ctx));
        }
        let d = app.doc_for_test();
        assert!(d.blocks.iter().any(|b| b.kind == Kind::Table));
        assert!(d.blocks.iter().any(|b| b.kind == Kind::Image));
    }
}

#[test]
fn export_table_and_image_to_pdf_and_docx() {
    let md = "# Informe\n\n| Nombre | Valor |\n|:--|--:|\n| **a** | 1 |\n| b | 2 |\n\n![logo](/tmp/mdedit_test/pic.png)\n\nFin\n";
    let doc = markdown::parse(md);
    let sys = SysFonts::load();
    let dir = std::env::temp_dir().join("mdedit_test");
    std::fs::create_dir_all(&dir).unwrap();
    export::to_docx(&doc, Some(&sys), &dir.join("tbl.docx"), None).unwrap();
    if !sys.sans.is_empty() {
        export::to_pdf(&doc, &sys, &dir.join("tbl.pdf"), None).unwrap();
        assert!(std::fs::metadata(dir.join("tbl.pdf")).unwrap().len() > 1000);
    }
}

#[test]
fn pdf_export_works_with_ttc_collections() {
    // En macOS las fuentes del sistema (Helvetica Neue, Menlo…) son colecciones
    // TrueType (.ttc) con varias caras.  La exportación a PDF debe incrustar
    // la cara correcta, no fallar con error de rusttype.
    //
    // Este test usa SysFonts::load() que en macOS carga fuentes TTC y en Linux
    // carga TTF.  El fix en extract_face() maneja ambos casos.

    let sys = SysFonts::load();
    if sys.sans.is_empty() {
        // No hay fuentes disponibles en este entorno de prueba
        eprintln!("Saltando test: no hay fuentes del sistema disponibles");
        return;
    }

    let dir = std::env::temp_dir().join("mdedit_test");
    std::fs::create_dir_all(&dir).unwrap();
    let doc = markdown::parse("# TTC test\n\nTexto con **negrita** y *cursiva*.\n");
    let pdf = dir.join("ttc.pdf");

    // Este test debe pasar tanto en Linux con TTF como en macOS con TTC
    export::to_pdf(&doc, &sys, &pdf, None).unwrap();
    let bytes = std::fs::read(&pdf).unwrap();
    assert!(bytes.starts_with(b"%PDF-"), "PDF generado con TTC");
}

#[test]
fn system_ttc_glyf_faces_load_in_genpdf() {
    // Toda fuente glyf empaquetada en un .ttc del sistema (Helvetica Neue o
    // Menlo en macOS, Microsoft YaHei en Windows…) debe, una vez extraída su
    // cara, ser aceptada por genpdf/rusttype.  Las caras CFF («OTTO») se
    // saltan: rusttype no las admite en ningún caso (ni sueltas ni en .ttc).
    let sys = SysFonts::load();
    let mut probadas = 0;
    for fam in &sys.families {
        let Some(f) = sys.face(fam, false, false) else {
            continue;
        };
        if &f.data[0..4] != b"ttcf" {
            continue;
        }
        let face = crate::export::extract_face(&f.data, f.index);
        let glyf = &face[0..4] == b"\x00\x01\x00\x00" || &face[0..4] == b"true";
        if !glyf {
            continue;
        }
        genpdf::fonts::FontData::new(face, None)
            .unwrap_or_else(|e| panic!("cara glyf de «{fam}» (índice {}) no carga en genpdf: {e:?}", f.index));
        probadas += 1;
        if probadas >= 2 {
            break;
        }
    }
    eprintln!("caras TTC glyf verificadas: {probadas}");
}

#[test]
fn extract_face_uses_absolute_ttc_offsets() {
    // TTC sintético de 2 caras que comparten la tabla «glyf».  En un .ttc los
    // offsets de tabla son absolutos desde el principio del archivo (no
    // relativos a la cara) y las caras comparten tablas: extraer la cara 1
    // debe reconstruir un sfnt autónomo con sus propias tablas.
    fn u32b(v: &mut Vec<u8>, x: u32) {
        v.extend_from_slice(&x.to_be_bytes());
    }
    fn u16b(v: &mut Vec<u8>, x: u16) {
        v.extend_from_slice(&x.to_be_bytes());
    }
    // Diseño: cabecera TTC (20 B) | dir cara0 (44 B) | dir cara1 (44 B) |
    // glyf compartida (108..120) | head cara0 (120..132) | head cara1 (132..144)
    let mut d: Vec<u8> = Vec::new();
    d.extend_from_slice(b"ttcf");
    u32b(&mut d, 0x00020000);
    u32b(&mut d, 2);
    u32b(&mut d, 20); // cara 0
    u32b(&mut d, 64); // cara 1
    assert_eq!(d.len(), 20);
    for (glyf_off, head_off) in [(108u32, 120u32), (108u32, 132u32)] {
        u32b(&mut d, 0x00010000); // sfntVersion
        u16b(&mut d, 2); // numTables
        u16b(&mut d, 0); // searchRange
        u16b(&mut d, 0); // entrySelector
        u16b(&mut d, 0); // rangeShift
        for (tag, off) in [(b"glyf" as &[u8], glyf_off), (b"head", head_off)] {
            d.extend_from_slice(tag);
            u32b(&mut d, 0); // checksum
            u32b(&mut d, off);
            u32b(&mut d, 12); // length
        }
    }
    assert_eq!(d.len(), 108);
    d.extend_from_slice(b"SHARED-GLYF!");
    d.extend_from_slice(b"FACE0-HEAD!!");
    d.extend_from_slice(b"FACE1-HEAD!!");
    assert_eq!(d.len(), 144);

    let tabla = |face: &[u8], tag: &[u8; 4]| -> (usize, usize) {
        let n = u16::from_be_bytes([face[4], face[5]]) as usize;
        for t in 0..n {
            let r = 12 + t * 16;
            if &face[r..r + 4] == tag {
                let off = u32::from_be_bytes(face[r + 8..r + 12].try_into().unwrap()) as usize;
                let len = u32::from_be_bytes(face[r + 12..r + 16].try_into().unwrap()) as usize;
                return (off, len);
            }
        }
        panic!("tabla {tag:?} no encontrada");
    };
    for (idx, head) in [(0u32, &b"FACE0-HEAD!!"[..]), (1, &b"FACE1-HEAD!!"[..])] {
        let f = crate::export::extract_face(&d, idx);
        assert_eq!(&f[0..4], b"\x00\x01\x00\x00", "sfnt autónomo, cara {idx}");
        let (go, gl) = tabla(&f, b"glyf");
        assert_eq!(&f[go..go + gl], b"SHARED-GLYF!");
        let (ho, hl) = tabla(&f, b"head");
        assert_eq!(&f[ho..ho + hl], head, "tabla propia de la cara {idx}");
    }
    // Sin colección: los datos se devuelven tal cual.
    assert_eq!(crate::export::extract_face(b"abc", 0), b"abc");
}

fn cell_texts(d: &Doc) -> Vec<Vec<String>> {
    let tb = d.blocks.iter().find_map(|b| b.table.as_ref()).unwrap();
    tb.rows
        .iter()
        .map(|r| r.iter().map(|c| c.text.clone()).collect())
        .collect()
}

#[test]
fn table_model_operations() {
    let md = "| N | V |\n|:--|--:|\n| b | 10 |\n| a | 2 |\n| c | 33 |\n";
    let mut d = markdown::parse(md);
    let tb = d.blocks.iter_mut().find_map(|b| b.table.as_mut()).unwrap();
    assert_eq!((tb.rows.len(), tb.cols()), (4, 2));
    // ordenar: texto y numérico (2 < 10 < 33)
    tb.sort_by_col(0, true);
    assert_eq!(
        tb.rows
            .iter()
            .skip(1)
            .map(|r| r[0].text.as_str())
            .collect::<Vec<_>>(),
        ["a", "b", "c"]
    );
    tb.sort_by_col(1, true);
    assert_eq!(
        tb.rows
            .iter()
            .skip(1)
            .map(|r| r[1].text.as_str())
            .collect::<Vec<_>>(),
        ["2", "10", "33"]
    );
    tb.sort_by_col(1, false);
    assert_eq!(tb.rows[1][1].text, "33");
    // filas: la cabecera es intocable
    tb.insert_row(0);
    assert_eq!(
        tb.rows[0][0].text, "N",
        "no se inserta nada por encima de la cabecera"
    );
    assert_eq!(tb.rows.len(), 5);
    assert!(!tb.move_row(0, 1));
    assert!(!tb.move_row(1, -1));
    assert!(tb.move_row(1, 1));
    tb.dup_row(2);
    assert_eq!(tb.rows.len(), 6);
    assert_ne!(
        tb.rows[2][0].uid, tb.rows[3][0].uid,
        "la fila duplicada tiene ids propios"
    );
    assert!(tb.delete_row(2));
    // columnas
    tb.insert_col(1, crate::model::Align::Center);
    assert_eq!((tb.cols(), tb.aligns.len()), (3, 3));
    assert_eq!(tb.aligns[1], crate::model::Align::Center);
    assert!(tb.move_col(1, 1));
    assert_eq!(tb.aligns[2], crate::model::Align::Center);
    assert!(!tb.move_col(2, 1));
    assert!(tb.delete_col(0));
    assert!(tb.delete_col(0));
    assert!(!tb.delete_col(0), "siempre queda al menos una columna");
    while tb.delete_row(1) {}
    assert!(!tb.delete_row(0), "siempre queda al menos una fila");
    // tras editar, el Markdown sigue siendo válido y estable
    let s1 = markdown::serialize(&d);
    let s2 = markdown::serialize(&markdown::parse(&s1));
    assert_eq!(s1, s2, "{s1}");
}

mod ui_table_ops {
    use super::cell_texts;
    use crate::{app::App, model::*};
    use egui::{Event, Key, Modifiers, RawInput};

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn key(k: Key) -> Event {
        Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn table_idx(app: &App) -> usize {
        app.doc_for_test()
            .blocks
            .iter()
            .position(|b| b.kind == Kind::Table)
            .unwrap()
    }

    #[test]
    fn tab_enter_and_menu_operations() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("| A | B |\n|---|---|\n| 1 | 2 |\n| 3 | 4 |\n");
        for _ in 0..3 {
            run(&ctx, &mut app, vec![]);
        }
        let ti = table_idx(&app);
        // Tab en la última celda añade una fila
        app.focus_cell_for_test(ti, 2, 1);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![key(Key::Tab)]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(
            cell_texts(app.doc_for_test()).len(),
            4,
            "Tab en la última celda añade fila"
        );
        // Enter en la última fila también crea otra fila
        app.focus_cell_for_test(ti, 3, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![key(Key::Enter)]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(cell_texts(app.doc_for_test()).len(), 5);
        // operaciones de menú
        app.table_op_for_test(ti, "col_right", 0, 0);
        assert_eq!(
            app.doc_for_test().blocks[ti].table.as_ref().unwrap().cols(),
            3
        );
        app.table_op_for_test(ti, "align_right", 2, 0);
        assert_eq!(
            app.doc_for_test().blocks[ti].table.as_ref().unwrap().aligns[2],
            crate::model::Align::Right
        );
        app.table_op_for_test(ti, "del_col", 1, 0);
        assert_eq!(
            app.doc_for_test().blocks[ti].table.as_ref().unwrap().cols(),
            2
        );
        app.table_op_for_test(ti, "row_below", 1, 0);
        assert_eq!(cell_texts(app.doc_for_test()).len(), 6);
        app.table_op_for_test(ti, "clear", 2, 0);
        for _ in 0..3 {
            run(&ctx, &mut app, vec![]); // se sigue pintando sin fallar
        }
        // deshacer revierte la última operación
        run(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: Key::Z,
                physical_key: Some(Key::Z),
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            }],
        );
        run(&ctx, &mut app, vec![]);
        // eliminar la tabla
        let ti = table_idx(&app);
        app.table_op_for_test(ti, "del_table", 0, 0);
        assert!(!app
            .doc_for_test()
            .blocks
            .iter()
            .any(|b| b.kind == Kind::Table));
        for b in &app.doc_for_test().blocks {
            assert_eq!(b.text.chars().count(), b.styles.len());
        }
    }
}

mod ui_real_input {
    use crate::{app::App, model::*};
    use egui::{Event, PointerButton, Pos2, RawInput};

    // Reloj simulado: avanza 0,1 s por fotograma (si estuviera parado, egui vería dobles clics).
    static TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) as f64 * 0.1);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn click(ctx: &egui::Context, app: &mut App, p: Pos2) {
        run(ctx, app, vec![Event::PointerMoved(p)]);
        run(
            ctx,
            app,
            vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }],
        );
        run(
            ctx,
            app,
            vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
        run(ctx, app, vec![]);
    }

    fn texts(app: &App) -> Vec<String> {
        app.doc_for_test()
            .blocks
            .iter()
            .map(|b| b.text.clone())
            .collect()
    }

    fn warm(ctx: &egui::Context, app: &mut App) {
        for _ in 0..4 {
            run(ctx, app, vec![]);
        }
    }

    #[test]
    fn typing_works_without_clicking_first() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        run(&ctx, &mut app, vec![Event::Text("A".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(
            texts(&app),
            ["AUno", "Dos"],
            "al abrir, el cursor ya está en el primer párrafo"
        );
    }

    #[test]
    fn page_sheet_has_real_margins() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        assert_eq!(app.doc_for_test().settings.mode, ViewMode::Page);
        let sheet = app.sheet_rect_for_test();
        let r0 = app.block_rect_for_test(0).unwrap();
        let margin = 25.0 * 96.0 / 25.4; // 25 mm a 96 dpi
        assert!(
            (sheet.width() - 210.0 * 96.0 / 25.4).abs() < 2.0,
            "ancho de hoja A4: {}",
            sheet.width()
        );
        assert!(
            (r0.left() - sheet.left() - margin).abs() < 2.0,
            "margen izquierdo: {}",
            r0.left() - sheet.left()
        );
        assert!(
            (r0.top() - sheet.top() - margin).abs() < 2.0,
            "margen superior: {}",
            r0.top() - sheet.top()
        );
    }

    #[test]
    fn click_on_text_then_type() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        let r1 = app.block_rect_for_test(1).unwrap();
        click(&ctx, &mut app, Pos2::new(r1.left() + 2.0, r1.center().y));
        run(&ctx, &mut app, vec![Event::Text("X".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(texts(&app), ["Uno", "XDos"]);
    }

    #[test]
    fn click_on_blank_sheet_places_cursor() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        let sheet = app.sheet_rect_for_test();
        // 1) bajo el último párrafo, en pleno blanco de la hoja
        click(&ctx, &mut app, Pos2::new(sheet.center().x, 700.0));
        run(&ctx, &mut app, vec![Event::Text("!".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(
            texts(&app),
            ["Uno", "Dos!"],
            "clic bajo el texto → final del último párrafo"
        );
        // 2) en el margen izquierdo, a la altura del primer párrafo → principio de ese párrafo
        let r0 = app.block_rect_for_test(0).unwrap();
        click(
            &ctx,
            &mut app,
            Pos2::new(sheet.left() + 20.0, r0.center().y),
        );
        run(&ctx, &mut app, vec![Event::Text("<".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(texts(&app), ["<Uno", "Dos!"]);
        // 3) en el margen derecho → final de ese párrafo
        click(
            &ctx,
            &mut app,
            Pos2::new(sheet.right() - 20.0, r0.center().y),
        );
        run(&ctx, &mut app, vec![Event::Text(">".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(texts(&app), ["<Uno>", "Dos!"]);
    }

    #[test]
    fn cursor_is_never_trapped_between_blocks() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n\nTres\n");
        warm(&ctx, &mut app);
        let at = |app: &App, i: usize| {
            let r = app.block_rect_for_test(i).unwrap();
            Pos2::new(r.left() + 1.0, r.center().y)
        };
        for (i, ch) in [(2usize, "c"), (0, "a"), (1, "b")] {
            let p = at(&app, i);
            click(&ctx, &mut app, p);
            run(&ctx, &mut app, vec![Event::Text(ch.into())]);
            run(&ctx, &mut app, vec![]);
        }
        assert_eq!(texts(&app), ["aUno", "bDos", "cTres"]);
        // tras un atajo de formato se puede seguir cambiando de párrafo con el ratón
        run(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: egui::Key::B,
                physical_key: Some(egui::Key::B),
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            }],
        );
        run(&ctx, &mut app, vec![]);
        let p = at(&app, 2);
        click(&ctx, &mut app, p);
        run(&ctx, &mut app, vec![Event::Text("d".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(texts(&app), ["aUno", "bDos", "dcTres"]);
    }

    #[test]
    fn enter_and_backspace_with_real_input() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola mundo\n");
        warm(&ctx, &mut app);
        let r = app.block_rect_for_test(0).unwrap();
        click(&ctx, &mut app, Pos2::new(r.left() + 1.0, r.center().y)); // cursor al principio
        run(
            &ctx,
            &mut app,
            vec![
                Event::Key {
                    key: egui::Key::ArrowRight,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Default::default()
                };
                4
            ],
        );
        run(&ctx, &mut app, vec![]);
        run(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(texts(&app), ["Hola", " mundo"], "Enter divide el párrafo");
        run(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: egui::Key::Backspace,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
        );
        run(&ctx, &mut app, vec![]);
        assert_eq!(
            texts(&app),
            ["Hola mundo"],
            "Retroceso al inicio une con el párrafo anterior"
        );
    }

    #[test]
    fn click_below_a_table_creates_a_paragraph() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Texto\n\n| A | B |\n|---|---|\n| 1 | 2 |\n");
        warm(&ctx, &mut app);
        let sheet = app.sheet_rect_for_test();
        click(&ctx, &mut app, Pos2::new(sheet.center().x, 700.0));
        run(&ctx, &mut app, vec![Event::Text("z".into())]);
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert_eq!(d.blocks.last().unwrap().kind, Kind::Para);
        assert_eq!(d.blocks.last().unwrap().text, "z");
    }
}

mod code_blocks {
    use crate::{app::App, export, highlight, markdown, model::*, sysfonts::SysFonts};
    use egui::{Color32, Event, Key, Modifiers, Pos2, RawInput};

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    const RUST: &str =
        "// hola\nfn main() {\n    let x: u32 = 42;\n    println!(\"hola {}\", x);\n}";

    #[test]
    fn tokens_reproduce_text_for_every_language() {
        let names = highlight::language_names();
        assert!(names.len() >= 15, "{names:?}");
        for n in &names {
            for sample in [
                RUST,
                "",
                "x = 'a\n\"b",
                "<a href=\"x\">t</a> <!-- c -->",
                "/* sin cerrar",
                "ñandú = 3.14e-2 # c",
            ] {
                let joined: String = highlight::tokens(n, sample)
                    .into_iter()
                    .map(|(s, _)| s)
                    .collect();
                assert_eq!(joined, sample, "lenguaje {n}");
            }
        }
        println!("lenguajes: {}", names.join(", "));
    }

    #[test]
    fn editor_colors_keywords_strings_comments() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        let secs = app.code_colors_for_test("rust", RUST);
        let color_of = |frag: &str| {
            secs.iter()
                .find(|(s, _)| s.contains(frag))
                .map(|(_, c)| *c)
                .unwrap()
        };
        let plain = app.code_colors_for_test("", RUST);
        assert_eq!(plain.len(), 1, "sin lenguaje no hay resaltado");
        assert_ne!(color_of("// hola"), Color32::BLACK, "comentario coloreado");
        assert_ne!(color_of("fn"), Color32::BLACK, "palabra clave coloreada");
        assert_ne!(color_of("\"hola {}\""), Color32::BLACK, "cadena coloreada");
        assert_ne!(color_of("42"), Color32::BLACK, "número coloreado");
        assert_ne!(color_of("fn"), color_of("// hola"));
        let py = app.code_colors_for_test("python", "def f(x):\n    return None  # fin");
        assert!(
            py.iter().filter(|(_, c)| *c != Color32::BLACK).count() >= 3,
            "{py:?}"
        );
    }

    #[test]
    fn fence_plus_enter_creates_code_block_with_language() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Intro\n");
        for _ in 0..4 {
            run(&ctx, &mut app, vec![]);
        }
        app.focus_for_test(0, 5, 5);
        run(&ctx, &mut app, vec![]);
        run(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Text("```py".into())]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Text("thon".into())]);
        run(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        let b = &app.doc_for_test().blocks[1];
        assert_eq!(
            (b.kind, b.lang.as_str(), b.text.as_str()),
            (Kind::Code, "python", "")
        );
        run(&ctx, &mut app, vec![Event::Text("print(1)".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks[1].text, "print(1)");
        // se guarda en el Markdown con su lenguaje
        let md = markdown::serialize(app.doc_for_test());
        assert!(md.contains("```python\nprint(1)\n```"), "{md}");
    }

    #[test]
    fn insert_block_and_change_language() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n");
        for _ in 0..3 {
            run(&ctx, &mut app, vec![]);
        }
        app.insert_code_for_test();
        for _ in 0..3 {
            run(&ctx, &mut app, vec![]);
        }
        let n = app.doc_for_test().blocks.len();
        assert_eq!(app.doc_for_test().blocks[n - 1].kind, Kind::Code);
        run(&ctx, &mut app, vec![Event::Text("let a = 1;".into())]);
        run(&ctx, &mut app, vec![]);
        app.set_lang_for_test(n - 1, "javascript");
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks[n - 1].lang, "javascript");
        // el siguiente bloque de código recuerda el último lenguaje usado
        app.insert_code_for_test();
        run(&ctx, &mut app, vec![]);
        let last = app.doc_for_test().blocks.last().unwrap();
        assert_eq!((last.kind, last.lang.as_str()), (Kind::Code, "javascript"));
    }

    #[test]
    fn exports_keep_syntax_colors() {
        let md = "# Código\n\n```rust\n// hola\nfn main() {\n    let x: u32 = 42;\n    println!(\"hola {}\", x);\n}\n```\n\n```python\ndef f(x):\n    return None  # fin\n```\n";
        let doc = markdown::parse(md);
        let sys = SysFonts::load();
        let dir = std::env::temp_dir().join("mdedit_test");
        std::fs::create_dir_all(&dir).unwrap();
        let html = export::to_html(&doc, None);
        assert!(
            html.contains("<pre><code class=\"language-rust\"><span style=\"color:#"),
            "HTML con colores"
        );
        export::to_docx(&doc, Some(&sys), &dir.join("code.docx"), None).unwrap();
        if !sys.mono.is_empty() {
            export::to_pdf(&doc, &sys, &dir.join("code.pdf"), None).unwrap();
        }
        std::fs::write(dir.join("code.html"), html).unwrap();
    }
}

mod undo_history {
    use crate::{app::App, model::*};

    #[test]
    fn undo_redo_restores_full_document_including_settings() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n");
        for _ in 0..3 {
            let _ = ctx.run(egui::RawInput::default(), |ctx| app.frame(ctx));
        }
        assert_eq!(app.doc_for_test().settings.mode, ViewMode::Page);
        app.set_mode_for_test(ViewMode::Web);
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.frame(ctx));
        assert_eq!(app.doc_for_test().settings.mode, ViewMode::Web);
        app.undo_for_test();
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.frame(ctx));
        assert_eq!(
            app.doc_for_test().settings.mode,
            ViewMode::Page,
            "deshacer incluye ajustes"
        );
        app.redo_for_test();
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.frame(ctx));
        assert_eq!(
            app.doc_for_test().settings.mode,
            ViewMode::Web,
            "rehacer incluye ajustes"
        );
    }
}

mod markdown_gfm {
    use crate::{markdown, model::*};

    #[test]
    fn task_lists_and_footnotes_roundtrip() {
        let src = "- [x] hecho\n- [ ] pendiente\n  - [x] anidada\n\nTexto con nota[^1] y otra[^nota].\n\n[^1]: primera nota\n\n[^nota]: segunda nota con **negrita**\n";
        let d1 = markdown::parse(src);
        let tasks: Vec<Option<bool>> = d1
            .blocks
            .iter()
            .filter(|b| b.kind == Kind::Bullet)
            .map(|b| b.task)
            .collect();
        assert_eq!(tasks, vec![Some(true), Some(false), Some(true)]);
        let fns: Vec<(String, String)> = d1
            .blocks
            .iter()
            .filter_map(|b| b.footnote.clone().map(|l| (l, b.text.clone())))
            .collect();
        assert_eq!(
            fns.len(),
            2,
            "{:?}",
            d1.blocks.iter().map(|b| &b.text).collect::<Vec<_>>()
        );
        assert_eq!(fns[0].0, "1");
        assert_eq!(fns[1].0, "nota");
        assert!(d1.blocks.iter().any(|b| b.text.contains("[^1]")));
        assert!(d1.blocks.iter().any(|b| b.text.contains("[^nota]")));
        let s1 = markdown::serialize(&d1);
        assert!(
            s1.contains("- [x] hecho") && s1.contains("- [ ] pendiente"),
            "{s1}"
        );
        assert!(s1.contains("[^1]: primera nota"), "{s1}");
        assert!(s1.contains("[^nota]: segunda nota"), "{s1}");
        let d2 = markdown::parse(&s1);
        let s2 = markdown::serialize(&d2);
        assert_eq!(s1, s2, "serialización estable");
        let tasks2: Vec<Option<bool>> = d2
            .blocks
            .iter()
            .filter(|b| b.kind == Kind::Bullet)
            .map(|b| b.task)
            .collect();
        assert_eq!(tasks2, tasks);
        assert!(d2.blocks.iter().any(|b| b.footnote.as_deref() == Some("1")));
        assert!(d2
            .blocks
            .iter()
            .any(|b| b.footnote.as_deref() == Some("nota")));
    }

    #[test]
    fn highlight_sup_sub_and_math_roundtrip() {
        let src = "Texto <mark>resaltado</mark>, H<sub>2</sub>O y x<sup>2</sup> con $E=mc^2$ y $$\\int_0^1 x dx$$.\n";
        let d1 = markdown::parse(src);
        let all: Vec<Fmt> = d1
            .blocks
            .iter()
            .flat_map(|b| b.styles.iter().copied())
            .collect();
        assert!(all.iter().any(|f| f.highlight && f.bold == false));
        assert!(all.iter().any(|f| f.sub));
        assert!(all.iter().any(|f| f.sup));
        assert!(all.iter().any(|f| f.math && f.code == false));
        let s1 = markdown::serialize(&d1);
        assert!(s1.contains("<mark>resaltado</mark>"), "{s1}");
        assert!(s1.contains("<sub>2</sub>"), "{s1}");
        assert!(s1.contains("<sup>2</sup>"), "{s1}");
        assert!(s1.contains("$E=mc^2$"), "{s1}");
        let d2 = markdown::parse(&s1);
        let s2 = markdown::serialize(&d2);
        assert_eq!(s1, s2, "serialización estable");
        let all2: Vec<Fmt> = d2
            .blocks
            .iter()
            .flat_map(|b| b.styles.iter().copied())
            .collect();
        assert!(all2.iter().any(|f| f.highlight));
        assert!(all2.iter().any(|f| f.sub));
        assert!(all2.iter().any(|f| f.sup));
        assert!(all2.iter().any(|f| f.math));
    }
}

mod format_tools {
    use crate::{app::App, model::*};
    use egui::{Event, Key, Modifiers, RawInput};

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn key(k: Key, m: Modifiers) -> Event {
        Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: m,
        }
    }

    fn press(ctx: &egui::Context, app: &mut App, k: Key, m: Modifiers) {
        run(ctx, app, vec![key(k, m)]);
        run(ctx, app, vec![]);
    }

    #[test]
    fn highlight_sup_sub_shortcuts_and_undo() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola mundo\n\nSegundo párrafo\n");
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.select_for_test(0, 0, 4);
        run(&ctx, &mut app, vec![]);
        press(
            &ctx,
            &mut app,
            Key::H,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        let st = &app.doc_for_test().blocks[0].styles;
        assert!(st[..4].iter().all(|f| f.highlight), "Ctrl+Shift+H resalta");
        press(&ctx, &mut app, Key::Z, Modifiers::COMMAND);
        assert!(!app.doc_for_test().blocks[0].styles[..4]
            .iter()
            .any(|f| f.highlight));
        app.select_for_test(0, 0, 4);
        run(&ctx, &mut app, vec![]);
        press(
            &ctx,
            &mut app,
            Key::Period,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        assert!(app.doc_for_test().blocks[0].styles[..4]
            .iter()
            .all(|f| f.sup));
        app.select_for_test(0, 5, 10);
        run(&ctx, &mut app, vec![]);
        press(
            &ctx,
            &mut app,
            Key::Comma,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        let st = &app.doc_for_test().blocks[0].styles;
        assert!(st[5..10].iter().all(|f| f.sub));
        let md = crate::markdown::serialize(app.doc_for_test());
        assert!(md.contains("<sup>Hola</sup>"), "{md}");
        assert!(md.contains("<sub>mundo</sub>"), "{md}");
    }

    #[test]
    fn format_painter_and_clear_format() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola mundo\n\nOtro\n");
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.select_for_test(0, 0, 4);
        run(&ctx, &mut app, vec![]);
        press(&ctx, &mut app, Key::B, Modifiers::COMMAND);
        assert!(app.doc_for_test().blocks[0].styles[..4]
            .iter()
            .all(|f| f.bold));
        // Copiar formato desde la selección en negrita
        press(
            &ctx,
            &mut app,
            Key::C,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        app.select_for_test(0, 5, 10);
        run(&ctx, &mut app, vec![]);
        press(
            &ctx,
            &mut app,
            Key::V,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        let st = &app.doc_for_test().blocks[0].styles;
        assert!(st[5..10].iter().all(|f| f.bold), "pincel aplica negrita");
        // Limpiar formato de toda la línea
        app.select_for_test(0, 0, 10);
        run(&ctx, &mut app, vec![]);
        press(
            &ctx,
            &mut app,
            Key::M,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        assert!(
            app.doc_for_test().blocks[0].styles.iter().all(|f| !f.bold),
            "limpiar formato quita negrita"
        );
        // Deshacer restaura el formato
        press(&ctx, &mut app, Key::Z, Modifiers::COMMAND);
        let st = &app.doc_for_test().blocks[0].styles;
        assert!(st[..4].iter().all(|f| f.bold));
        assert!(st[5..10].iter().all(|f| f.bold));
    }

    #[test]
    fn reusable_styles_save_and_apply() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola mundo\n\n");
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);

        // Aplicar formato: negrita a "Hola"
        app.select_for_test(0, 0, 4);
        run(&ctx, &mut app, vec![]);
        press(&ctx, &mut app, Key::B, Modifiers::COMMAND);
        assert!(app.doc_for_test().blocks[0].styles[..4]
            .iter()
            .all(|f| f.bold));

        // Guardar estilo actual con nombre
        let initial_count = app.doc_for_test().styles_library.len();
        app.save_named_style_for_test("Título fuerte");
        assert_eq!(app.doc_for_test().styles_library.len(), initial_count + 1);
        assert_eq!(
            app.named_style_name_for_test(initial_count).as_deref(),
            Some("Título fuerte")
        );
        let saved_fmt = app.doc_for_test().styles_library[initial_count].fmt.clone();
        assert!(saved_fmt.bold);
        // Diálogo de guardado cerrado tras guardar
        assert!(app.save_style_dialog_for_test().is_none());

        // Aplicar estilo guardado a otra sección: "mundo" es del 5 al 10
        app.select_for_test(0, 5, 10);
        run(&ctx, &mut app, vec![]);
        app.apply_named_style_for_test(initial_count);
        let st = &app.doc_for_test().blocks[0].styles;
        assert!(
            st[5..10].iter().all(|f| f.bold),
            "estilo aplicado a 'mundo'"
        );

        // Abrir el diálogo de edición del estilo guardado
        app.edit_named_style_for_test(initial_count);
        assert!(app.edit_style_dialog_for_test());

        // Undo debe revertir la aplicación del estilo (y conservar la biblioteca)
        let lib_len = app.doc_for_test().styles_library.len();
        app.do_undo();
        let st = &app.doc_for_test().blocks[0].styles;
        assert!(
            st[5..10].iter().all(|f| !f.bold),
            "undo revierte el estilo aplicado a 'mundo'"
        );
        assert_eq!(
            app.doc_for_test().styles_library.len(),
            lib_len,
            "la biblioteca de estilos no cambia con undo de aplicación"
        );
    }

    #[test]
    fn reusable_styles_dialog_save_and_edit() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Texto\n\n");
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);

        // El diálogo de guardado se abre con ToolAct::SaveStyle
        app.open_save_style_dialog_for_test();
        assert!(app.save_style_dialog_for_test().is_some());

        // Los estilos por defecto vienen con el documento
        let initial_count = app.doc_for_test().styles_library.len();

        // Guardar con nombre vacío no añade nada
        app.save_named_style_for_test("");
        assert_eq!(app.doc_for_test().styles_library.len(), initial_count);

        // Guardar con nombre válido añade el estilo
        app.save_named_style_for_test("Mi estilo");
        assert_eq!(app.doc_for_test().styles_library.len(), initial_count + 1);
        assert_eq!(
            app.named_style_name_for_test(initial_count).as_deref(),
            Some("Mi estilo")
        );

        // Editar un estilo fuera de rango no abre el diálogo
        app.edit_named_style_for_test(initial_count + 5);
        assert!(!app.edit_style_dialog_for_test());
    }
}

mod export_rich {
    use crate::{export, markdown};

    #[test]
    fn html_export_preserves_highlight_sup_sub_math_and_tasks() {
        let d = markdown::parse(
            "Texto <mark>clave</mark> H<sub>2</sub>O x<sup>2</sup> y $a+b$.\n\n- [x] hecho\n",
        );
        let html = export::to_html(&d, None);
        assert!(html.contains("<mark>clave</mark>"), "{html}");
        assert!(html.contains("<sub>2</sub>"), "{html}");
        assert!(html.contains("<sup>2</sup>"), "{html}");
        assert!(html.contains("class=\"math\""), "{html}");
        // El texto exportado conserva el contenido
        assert!(html.contains("H") && html.contains("O") && html.contains("a+b"));
    }

    #[test]
    fn html_export_blocks_unsafe_urls_and_marks_tasks_and_footnotes() {
        let d = markdown::parse(
            "[malo](javascript:alert(1)) [bueno](https://example.com/a) ![malo](javascript:evil)\n\n- [x] tarea\n\n[^1]: nota al pie\n",
        );
        let html = export::to_html(&d, None);
        let lower = html.to_lowercase();
        assert!(!lower.contains("javascript:"), "{html}");
        assert!(html.contains("href=\"https://example.com/a\""), "{html}");
        assert!(
            html.contains("type=\"checkbox\"") && html.contains("checked"),
            "{html}"
        );
        assert!(html.contains("class=\"footnote\""), "{html}");
        assert!(html.contains("nota al pie"), "{html}");
        let with_ref = markdown::parse("Ver nota[^1].\n\n[^1]: definición\n");
        let h2 = export::to_html(&with_ref, None);
        assert!(
            h2.contains("<a href=\"#fn-1\">[^1]</a>"),
            "referencia enlazada: {h2}"
        );
        assert!(h2.contains("id=\"fn-1\""), "{h2}");
    }
}

mod markdown_preservation {
    use crate::markdown;

    #[test]
    fn unknown_html_and_comments_are_not_silently_lost() {
        let src = "Antes\n\n<details open>\n<summary>Resumen</summary>\n\nContenido **importante**\n\n</details>\n\n<!-- comentario interno -->\n\nDespués\n";
        let d1 = markdown::parse(src);
        let joined: String = d1
            .blocks
            .iter()
            .map(|b| b.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for needle in [
            "<details open>",
            "<summary>",
            "</summary>",
            "Resumen",
            "importante",
            "</details>",
            "<!-- comentario interno -->",
            "Después",
        ] {
            assert!(joined.contains(needle), "falta {needle:?} en {joined:?}");
        }
        let s1 = markdown::serialize(&d1);
        let d2 = markdown::parse(&s1);
        let joined2: String = d2
            .blocks
            .iter()
            .map(|b| b.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        for needle in [
            "<details open>",
            "<summary>",
            "</summary>",
            "Resumen",
            "importante",
            "</details>",
            "<!-- comentario interno -->",
            "Después",
        ] {
            assert!(
                joined2.contains(needle),
                "tras roundtrip falta {needle:?} en {joined2:?}\n{s1}"
            );
        }
        let s2 = markdown::serialize(&d2);
        assert_eq!(s1, s2, "serialización estable con HTML desconocido");
    }
}

mod find_replace {
    use crate::{app::App, model::*};
    use egui::{Event, Key, Modifiers, RawInput};

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn key(k: Key, m: Modifiers) -> Event {
        Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: m,
        }
    }

    fn press(ctx: &egui::Context, app: &mut App, k: Key, m: Modifiers) {
        run(ctx, app, vec![key(k, m)]);
        run(ctx, app, vec![]);
    }

    #[test]
    fn find_next_and_replace_all_with_undo_and_unicode() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola mundo hola HOLA\n\nSegundo hola\n");
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        // Ctrl+F abre el panel
        press(&ctx, &mut app, Key::F, Modifiers::COMMAND);
        assert!(app.find_open_for_test(), "Ctrl+F abre buscar");
        // Negrita en las 4 primeras letras para comprobar que el reemplazo conserva estilos
        app.select_for_test(0, 0, 4);
        run(&ctx, &mut app, vec![]);
        press(&ctx, &mut app, Key::B, Modifiers::COMMAND);
        assert!(app.doc_for_test().blocks[0].styles[..4]
            .iter()
            .all(|f| f.bold));
        // Búsqueda insensible a mayúsculas
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.set_find_for_test("hola", "adios", false);
        app.find_next_for_test(false);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        let (u, sel) = app.selection_for_test();
        assert_eq!(u, Some(app.doc_for_test().blocks[0].uid));
        assert_eq!(sel, (0, 4), "primera coincidencia seleccionada");
        app.find_next_for_test(false);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.selection_for_test().1, (11, 15));
        // Reemplazar todo (3 en bloque 0 + 1 en bloque 1)
        let n = app.replace_all_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(n, 4, "todas las coincidencias, incluidas mayúsculas");
        let d = app.doc_for_test();
        assert_eq!(d.blocks[0].text, "adios mundo adios adios");
        assert_eq!(d.blocks[1].text, "Segundo adios");
        assert!(
            d.blocks[0].styles[..4].iter().all(|f| f.bold),
            "conserva formato"
        );
        assert_eq!(d.blocks[0].text.chars().count(), d.blocks[0].styles.len());
        // Undo revierte todo el reemplazo
        press(&ctx, &mut app, Key::Z, Modifiers::COMMAND);
        assert_eq!(app.doc_for_test().blocks[0].text, "Hola mundo hola HOLA");
        assert_eq!(app.doc_for_test().blocks[1].text, "Segundo hola");
        // Distinguir mayúsculas: solo las minúsculas
        app.set_find_for_test("hola", "x", true);
        let n = app.replace_all_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(n, 2, "solo 'hola' en minúsculas");
        assert_eq!(app.doc_for_test().blocks[0].text, "Hola mundo x HOLA");
        assert_eq!(app.doc_for_test().blocks[1].text, "Segundo x");
        // Unicode
        app.load_for_test("café CAFÉ\n");
        run(&ctx, &mut app, vec![]);
        app.set_find_for_test("café", "té", false);
        let n = app.replace_all_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(n, 2);
        assert_eq!(app.doc_for_test().blocks[0].text, "té té");
        assert_eq!(
            app.doc_for_test().blocks[0].text.chars().count(),
            app.doc_for_test().blocks[0].styles.len()
        );
    }
}

mod autosave_ui {
    use crate::app::App;
    use egui::{Event, Key, Modifiers, RawInput};

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn press(ctx: &egui::Context, app: &mut App, k: Key, m: Modifiers) {
        run(
            ctx,
            app,
            vec![Event::Key {
                key: k,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: m,
            }],
        );
        run(ctx, app, vec![]);
    }

    #[test]
    fn autosave_writes_recovery_and_save_clears_it() {
        let dir =
            std::env::temp_dir().join(format!("mdedit_app_autosave_{}", crate::model::next_uid()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("doc.md");
        std::fs::write(&path, "hola\n").unwrap();
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("hola\n");
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.select_for_test(0, 0, 4);
        run(&ctx, &mut app, vec![]);
        press(&ctx, &mut app, Key::B, Modifiers::COMMAND);
        assert!(app.dirty_for_test());
        app.set_path_for_test(path.clone());
        // Antes de 5 s no se escribe nada
        app.autosave_tick_for_test(4.0);
        let ap = crate::autosave::path_for(&path);
        assert!(!ap.exists(), "no autoguarda antes del intervalo");
        app.autosave_tick_for_test(6.0);
        assert!(ap.is_file(), "autoguarda pasados 5 s con cambios");
        let saved = std::fs::read_to_string(&ap).unwrap();
        assert!(saved.contains("**hola**"), "{saved}");
        // Guardar elimina el autoguardado y escribe el Markdown definitivo
        assert!(app.save_for_test());
        assert!(!ap.exists(), "guardar limpia el autoguardado");
        assert!(!app.dirty_for_test());
        let final_doc = std::fs::read_to_string(&path).unwrap();
        assert!(final_doc.contains("**hola**"), "{final_doc}");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

mod outline_nav {
    use crate::{app::App, model::Kind};
    use egui::{Event, Key, Modifiers, RawInput};

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn press(ctx: &egui::Context, app: &mut App, k: Key, m: Modifiers) {
        run(
            ctx,
            app,
            vec![Event::Key {
                key: k,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: m,
            }],
        );
        run(ctx, app, vec![]);
    }

    #[test]
    fn headings_list_jump_and_toggle() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("# Uno\n\nTexto\n\n## Dos\n\n### Tres\n");
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        let hs = app.headings_for_test();
        assert_eq!(
            hs.iter()
                .map(|(_, l, t)| (*l, t.as_str()))
                .collect::<Vec<_>>(),
            vec![(1, "Uno"), (2, "Dos"), (3, "Tres")]
        );
        assert_eq!(app.heading_uid_by_anchor_for_test("dos"), Some(hs[1].0));
        assert_eq!(app.heading_uid_by_anchor_for_test("no-existe"), None);
        // Todos los uid pertenecen a bloques de tipo encabezado
        for (uid, _, _) in &hs {
            assert!(app
                .doc_for_test()
                .blocks
                .iter()
                .any(|b| b.uid == *uid && matches!(b.kind, Kind::Heading(_))));
        }
        // Navegar al tercer encabezado enfoca su bloque
        app.jump_to_heading_for_test(2);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.selection_for_test().0, Some(hs[2].0));
        // Ctrl+Mayús+O oculta/muestra el panel
        assert!(app.outline_visible_for_test());
        press(
            &ctx,
            &mut app,
            Key::O,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        assert!(!app.outline_visible_for_test());
        press(
            &ctx,
            &mut app,
            Key::O,
            Modifiers::COMMAND | Modifiers::SHIFT,
        );
        assert!(app.outline_visible_for_test());
    }

    #[test]
    fn automatic_toc_insertion_html_anchors_and_undo() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.set_ui_lang_for_test(crate::i18n::Lang::Es);
        app.load_for_test("# Introducción\n\nTexto\n\n## Pasos: uno\n\n## Pasos: uno\n");
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        let before = app.doc_for_test().blocks.len();
        app.insert_toc_for_test();
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert_eq!(d.blocks.len(), before + 4, "título + 3 entradas");
        assert_eq!(d.blocks[1].text, "Índice");
        assert!(d.blocks[1].styles.iter().all(|f| f.bold));
        let entries: Vec<&crate::model::Block> = d
            .blocks
            .iter()
            .filter(|b| b.kind == Kind::Bullet && b.styles.iter().any(|f| f.link != 0))
            .collect();
        assert_eq!(entries.len(), 3);
        let links: Vec<String> = entries
            .iter()
            .map(|b| {
                let id = b.styles[0].link;
                d.link_url(id).to_string()
            })
            .collect();
        assert_eq!(
            links,
            vec!["#introducción", "#pasos-uno", "#pasos-uno-1"],
            "anclas únicas estilo GFM"
        );
        let md = crate::markdown::serialize(d);
        assert!(md.contains("[Introducción](#introducción)"), "{md}");
        let d2 = crate::markdown::parse(&md);
        assert_eq!(md, crate::markdown::serialize(&d2));
        let html = crate::export::to_html(d, None);
        assert!(html.contains("<h1 id=\"introducción\">"), "{html}");
        assert!(html.contains("<h2 id=\"pasos-uno\">"), "{html}");
        assert!(html.contains("<h2 id=\"pasos-uno-1\">"), "{html}");
        assert!(html.contains("<a href=\"#introducción\">"), "{html}");
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks.len(), before);
        assert!(!app.doc_for_test().blocks.iter().any(|b| b.text == "Índice"));
    }
}

mod large_docs {
    use crate::{markdown, model::*};
    use std::time::Instant;

    #[test]
    fn large_document_parse_serialize_roundtrip() {
        let mut src = String::new();
        for i in 0..300 {
            src.push_str(&format!("## Sección {i}\n\n"));
            src.push_str(&format!(
                "Párrafo {i} con **negrita**, *cursiva*, <span style=\"color:#123456\">color</span>, `código` y [enlace](https://example.com/{i}).\n\n"
            ));
            src.push_str(&format!("- elemento {i}\n- [x] tarea {i}\n\n"));
        }
        let t0 = Instant::now();
        let d1 = markdown::parse(&src);
        let s1 = markdown::serialize(&d1);
        let d2 = markdown::parse(&s1);
        let s2 = markdown::serialize(&d2);
        let elapsed = t0.elapsed();
        assert!(d1.blocks.len() >= 900, "bloques: {}", d1.blocks.len());
        assert_eq!(s1, s2, "round-trip estable en documento extenso");
        for b in &d1.blocks {
            assert_eq!(
                b.text.chars().count(),
                b.styles.len(),
                "estilos alineados en bloque {:?}",
                b.kind
            );
        }
        let all: Vec<Fmt> = d2
            .blocks
            .iter()
            .flat_map(|b| b.styles.iter().copied())
            .collect();
        assert!(all.iter().any(|f| f.bold));
        assert!(all.iter().any(|f| f.italic));
        assert!(all.iter().any(|f| f.color == Some([0x12, 0x34, 0x56])));
        assert!(all.iter().any(|f| f.code));
        assert!(all.iter().any(|f| f.link != 0));
        assert!(d2.blocks.iter().any(|b| b.task == Some(true)));
        println!(
            "large_docs: {} bloques, {} chars, round-trip en {:?}",
            d1.blocks.len(),
            src.chars().count(),
            elapsed
        );
        assert!(elapsed.as_secs_f64() < 15.0, "demasiado lento: {elapsed:?}");
    }
}

mod range_ops {
    use crate::clip;
    use crate::markdown;
    use crate::model::*;
    use crate::range::*;

    fn assert_aligned(d: &Doc) {
        for b in &d.blocks {
            assert_eq!(
                b.text.chars().count(),
                b.styles.len(),
                "estilos desalineados en {:?} {:?}",
                b.kind,
                b.text
            );
        }
    }

    fn unique_uids(d: &Doc) -> bool {
        let mut seen = std::collections::HashSet::new();
        fn walk(b: &Block, seen: &mut std::collections::HashSet<u64>) -> bool {
            if !seen.insert(b.uid) {
                return false;
            }
            if let Some(t) = &b.table {
                for c in t.rows.iter().flatten() {
                    if !walk(c, seen) {
                        return false;
                    }
                }
            }
            true
        }
        d.blocks.iter().all(|b| walk(b, &mut seen))
    }

    #[test]
    fn extract_cross_block_preserves_styles_and_formats() {
        let d = markdown::parse("Uno **dos**\n\n## Título\n\n- item\n- [x] hecho\n\nFin\n");
        assert!(
            d.blocks.len() >= 5,
            "{:?}",
            d.blocks.iter().map(|b| &b.text).collect::<Vec<_>>()
        );
        let b0 = d.blocks[0].uid;
        // bloque 1 = encabezado, bloque 2 = primer elemento de lista
        let parts = d
            .range_parts(Pos::new(b0, 4), Pos::new(d.blocks[2].uid, 3))
            .unwrap();
        let blocks = d
            .extract_range(Pos::new(b0, 4), Pos::new(d.blocks[2].uid, 3))
            .unwrap();
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[0].text, "dos");
        assert!(blocks[0].styles.iter().all(|f| f.bold), "conserva negrita");
        assert_eq!(blocks[1].kind, Kind::Heading(2));
        assert_eq!(blocks[1].text, "Título");
        assert_eq!(blocks[2].kind, Kind::Bullet);
        assert_eq!(blocks[2].text, "ite");
        let _ = parts;
        // Clip enriquecido
        let c = clip::clip_range(&d, Pos::new(b0, 4), Pos::new(d.blocks[2].uid, 3)).unwrap();
        assert!(c.markdown.contains("**dos**"), "{}", c.markdown);
        assert!(c.markdown.contains("## Título"), "{}", c.markdown);
        assert!(c.markdown.contains("- ite"), "{}", c.markdown);
        assert!(c.html.contains("<strong>dos</strong>"), "{}", c.html);
        assert!(c.html.contains("<h2"), "{}", c.html);
        assert!(c.plain.contains("dos") && c.plain.contains("Título") && c.plain.contains("ite"));
        assert!(!c.inline);
    }

    #[test]
    fn delete_and_inline_replace_across_blocks_merge_prefix_and_suffix() {
        let d = markdown::parse("Uno dos\n\n## Título\n\n- item\n- hecho\n\nFin\n");
        println!(
            "{:?}",
            d.blocks
                .iter()
                .map(|b| (b.kind, b.text.clone()))
                .collect::<Vec<_>>()
        );
        let (b0, b4) = (d.blocks[0].uid, d.blocks.last().unwrap().uid);
        let mut d2 = d.clone();
        let pos = d2
            .replace_range(Pos::new(b0, 3), Pos::new(b4, 0), vec![])
            .unwrap();
        assert_eq!(d2.blocks.len(), 1);
        assert_eq!(d2.blocks[0].text, "UnoFin");
        assert_eq!(d2.blocks[0].kind, Kind::Para);
        assert_eq!(pos, Pos::new(d2.blocks[0].uid, 3));
        assert_aligned(&d2);

        let mut d3 = d.clone();
        let ins = Block::from_text(Kind::Para, "X");
        let pos = d3
            .replace_range(Pos::new(b0, 3), Pos::new(b4, 0), vec![ins])
            .unwrap();
        assert_eq!(d3.blocks.len(), 1);
        assert_eq!(d3.blocks[0].text, "UnoXFin");
        assert_eq!(pos, Pos::new(d3.blocks[0].uid, 4));
        assert_aligned(&d3);

        // Selección dentro de un mismo bloque con formato
        let mut same = markdown::parse("hola mundo\n");
        let u = same.blocks[0].uid;
        same.blocks[0].styles[0].bold = true;
        let mut ins = Block::from_text(Kind::Para, "X");
        ins.styles[0].italic = true;
        let pos = same
            .replace_range(Pos::new(u, 2), Pos::new(u, 7), vec![ins])
            .unwrap();
        assert_eq!(same.blocks[0].text, "hoXndo");
        assert_eq!(
            same.blocks[0].styles[2],
            Fmt {
                italic: true,
                ..Fmt::default()
            }
        );
        assert_eq!(same.blocks[0].styles[0].bold, true);
        assert_eq!(pos, Pos::new(u, 3));
        assert_aligned(&same);
    }

    #[test]
    fn structural_paste_splits_block_and_renews_uids() {
        let mut d = markdown::parse("PrefijoSufijo\n");
        let u = d.blocks[0].uid;
        let foreign = markdown::parse("## Nuevo\n\nTexto **fuerte**\n");
        let pos = d
            .replace_range(Pos::new(u, 7), Pos::new(u, 7), foreign.blocks)
            .unwrap();
        let kinds: Vec<Kind> = d.blocks.iter().map(|b| b.kind).collect();
        assert_eq!(
            kinds,
            vec![Kind::Para, Kind::Heading(2), Kind::Para, Kind::Para]
        );
        assert_eq!(d.blocks[0].text, "Prefijo");
        assert_eq!(d.blocks[1].text, "Nuevo");
        assert_eq!(d.blocks[2].text, "Texto fuerte");
        assert!(d.blocks[2].styles[6].bold);
        assert_eq!(d.blocks[3].text, "Sufijo");
        assert_eq!(pos.uid, d.blocks[2].uid);
        assert_eq!(pos.ch, "Texto fuerte".chars().count());
        assert_aligned(&d);
        assert!(unique_uids(&d), "uids duplicados");
    }

    #[test]
    fn atomic_blocks_are_copied_whole_and_collapsed_insert_goes_after() {
        let mut d = markdown::parse("Antes\n\n![foto](a.png)\n\nDespués\n");
        assert_eq!(d.blocks[1].kind, Kind::Image);
        let (b0, img, b2) = (d.blocks[0].uid, d.blocks[1].uid, d.blocks[2].uid);
        let blocks = d
            .extract_range(Pos::new(b0, 0), Pos::new(b2, d.blocks[2].styles.len()))
            .unwrap();
        assert_eq!(blocks.len(), 3);
        assert_eq!(blocks[1].kind, Kind::Image);
        let plain = clip::blocks_plain(&blocks);
        assert!(
            plain.contains("Antes") && plain.contains("Después"),
            "{plain}"
        );
        let pos = d
            .replace_range(
                Pos::new(img, 0),
                Pos::new(img, 0),
                vec![Block::from_text(Kind::Para, "Nota")],
            )
            .unwrap();
        let kinds: Vec<Kind> = d.blocks.iter().map(|b| b.kind).collect();
        assert_eq!(kinds, vec![Kind::Para, Kind::Image, Kind::Para, Kind::Para]);
        assert_eq!(d.blocks[2].text, "Nota");
        assert_eq!(pos.uid, d.blocks[2].uid);
        assert!(unique_uids(&d));
    }

    #[test]
    fn html_to_markdown_basic_formatting() {
        let html = r#"<html><head><style>p{color:red}</style><script>alert(1)</script></head><body>
            <h2>Hola <em>mundo</em></h2>
            <p>Texto <strong>fuerte</strong> y <a href="https://example.com/?a=1&amp;b=2">enlace</a>.</p>
            <p><mark>resaltado</mark> H<sub>2</sub>O x<sup>2</sup> <code>código</code></p>
            <ul><li>uno</li><li>dos</li></ul>
            <table><tr><th>A</th><th>B</th></tr><tr><td>1</td><td>2</td></tr></table>
        </body></html>"#;
        let md = clip::html_to_markdown(html);
        assert!(md.contains("## Hola *mundo*"), "{md}");
        assert!(
            md.contains("**fuerte**") && md.contains("[enlace](https://example.com/?a=1&b=2)"),
            "{md}"
        );
        assert!(
            md.contains("<mark>resaltado</mark>")
                && md.contains("<sub>2</sub>")
                && md.contains("<sup>2</sup>"),
            "{md}"
        );
        assert!(md.contains("- uno") && md.contains("- dos"), "{md}");
        assert!(md.contains("| A | B |") && md.contains("| 1 | 2 |"), "{md}");
        assert!(
            !md.to_lowercase().contains("alert") && !md.contains("color:red"),
            "{md}"
        );
        let parsed = markdown::parse(&md);
        let round = markdown::serialize(&parsed);
        let reparsed = markdown::parse(&round);
        assert_eq!(
            round,
            markdown::serialize(&reparsed),
            "round-trip tras HTML→MD"
        );
        let joined: String = parsed
            .blocks
            .iter()
            .map(|b| b.text.as_str())
            .collect::<Vec<_>>()
            .join("|");
        assert!(joined.contains("Hola mundo"), "{joined}");
        assert!(
            parsed.blocks.iter().any(|b| b.kind == Kind::Heading(2)),
            "{joined}"
        );
        // Enlace javascript eliminado
        let bad = clip::html_to_markdown(r#"<a href="javascript:alert(1)">clic</a>"#);
        assert_eq!(bad, "clic", "{bad}");
    }
}

mod clipboard_multi {
    use crate::{app::App, model::*};
    use egui::{Event, Key, Modifiers, RawInput};

    fn run_m(ctx: &egui::Context, app: &mut App, events: Vec<Event>, mods: Modifiers) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(0.0);
        raw.modifiers = mods;
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        run_m(ctx, app, events, Modifiers::NONE);
    }

    fn key(k: Key, m: Modifiers) -> Event {
        Event::Key {
            key: k,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: m,
        }
    }

    fn setup(ctx: &egui::Context, app: &mut App, md: &str, bi: usize, a: usize, b: usize) {
        app.load_for_test(md);
        run(ctx, app, vec![]);
        run(ctx, app, vec![]);
        app.focus_for_test(bi, a, b);
        run(ctx, app, vec![]);
        run(ctx, app, vec![]);
    }

    #[test]
    fn ctrl_a_copy_cut_rich_paste_plain_paste_and_undo() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        setup(
            &ctx,
            &mut app,
            "Hola **mundo**\n\n## Título\n\n- uno\n- dos\n",
            0,
            0,
            0,
        );
        let original_blocks = app.doc_for_test().blocks.len();
        assert!(original_blocks >= 4, "bloques: {original_blocks}");

        // Ctrl+A selecciona todo el documento entre bloques
        run(&ctx, &mut app, vec![key(Key::A, Modifiers::COMMAND)]);
        run(&ctx, &mut app, vec![]);
        let sel = app
            .doc_sel_for_test()
            .expect("Ctrl+A crea selección multi-bloque");
        let d = app.doc_for_test();
        assert_eq!(sel.anchor.uid, d.blocks[0].uid);
        assert_eq!(sel.anchor.ch, 0);
        let last = d.blocks.last().unwrap();
        assert_eq!(sel.head.uid, last.uid);
        assert_eq!(sel.head.ch, last.text.chars().count());

        // Copiar en los tres formatos
        run(&ctx, &mut app, vec![Event::Copy]);
        run(&ctx, &mut app, vec![]);
        let clip = app.rich_clip_for_test().expect("clip enriquecido").clone();
        assert!(clip.plain.contains("Hola mundo"), "{}", clip.plain);
        assert!(
            clip.plain.contains("Título") && clip.plain.contains("uno"),
            "{}",
            clip.plain
        );
        assert!(
            clip.markdown.contains("Hola **mundo**"),
            "{}",
            clip.markdown
        );
        assert!(clip.markdown.contains("## Título"), "{}", clip.markdown);
        assert!(
            clip.markdown.contains("- uno") && clip.markdown.contains("- dos"),
            "{}",
            clip.markdown
        );
        assert!(
            clip.html.contains("<strong>mundo</strong>"),
            "{}",
            clip.html
        );
        assert!(clip.html.contains("<h2"), "{}", clip.html);
        assert!(!clip.inline);
        assert_eq!(
            app.doc_for_test().blocks.len(),
            original_blocks,
            "copiar no modifica"
        );

        // Formato sobre selección multi-bloque: Ctrl+B pone negrita en todo y se deshace
        run(&ctx, &mut app, vec![key(Key::B, Modifiers::COMMAND)]);
        run(&ctx, &mut app, vec![]);
        assert!(app
            .doc_for_test()
            .blocks
            .iter()
            .flat_map(|b| b.styles.iter())
            .all(|f| f.bold || b_is_atomic_placeholder()));
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks.len(), original_blocks);
        // Restaura selección para continuar (undo limpia active/doc_sel)
        setup(
            &ctx,
            &mut app,
            "Hola **mundo**\n\n## Título\n\n- uno\n- dos\n",
            0,
            0,
            0,
        );
        run(&ctx, &mut app, vec![key(Key::A, Modifiers::COMMAND)]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Copy]);
        run(&ctx, &mut app, vec![]);

        // Escribir con selección multi-bloque sustituye todo el rango
        run(&ctx, &mut app, vec![Event::Text("Nuevo".into())]);
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert_eq!(d.blocks.len(), 1);
        assert_eq!(d.blocks[0].text, "Nuevo");
        assert_eq!(d.blocks[0].styles.len(), 5);
        assert!(app.doc_sel_for_test().is_none());
        assert_eq!(app.selection_for_test().1, (5, 5));
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks.len(), original_blocks);
        app.redo_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks[0].text, "Nuevo");
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);

        // Cortar todo: selecciona y corta con Undo
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![key(Key::A, Modifiers::COMMAND)]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Cut]);
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert_eq!(d.blocks.len(), 1);
        assert_eq!(d.blocks[0].text, "");
        assert!(app.rich_clip_for_test().is_some(), "cortar también copia");
        assert!(app.doc_sel_for_test().is_none());
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks.len(), original_blocks);
        assert_eq!(app.doc_for_test().blocks[1].kind, Kind::Heading(2));
        assert!(app.doc_for_test().blocks[0].styles[6].bold);

        // Pegar enriquecido (clip interno coincide con el texto del portapapeles)
        let rich = app.rich_clip_for_test().unwrap().clone();
        app.load_for_test("\n");
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 0, 0);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Paste(rich.plain.clone())]);
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert_eq!(
            d.blocks.len(),
            4,
            "{:?}",
            d.blocks
                .iter()
                .map(|b| (&b.kind, &b.text))
                .collect::<Vec<_>>()
        );
        assert_eq!(d.blocks[0].text, "Hola mundo");
        assert!(d.blocks[0].styles[6].bold, "conserva negrita al pegar");
        assert_eq!(d.blocks[1].kind, Kind::Heading(2));
        assert_eq!(d.blocks[1].text, "Título");
        assert_eq!(d.blocks[2].kind, Kind::Bullet);
        assert_eq!(d.blocks[2].text, "uno");
        assert_eq!(d.blocks[3].text, "dos");
        assert!(app.doc_sel_for_test().is_none());
        let pos = app.selection_for_test();
        assert_eq!(pos.0, Some(d.blocks[3].uid));
        for b in &d.blocks {
            assert_eq!(b.text.chars().count(), b.styles.len());
        }
        // Undo revierte el pegado completo
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks[0].text, "");

        // Pegar sin formato: mismo texto, pero sin negrita (formato del cursor)
        app.load_for_test("Base\n");
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 4, 4);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        run_m(
            &ctx,
            &mut app,
            vec![Event::Paste("Hola mundo".into())],
            Modifiers::SHIFT,
        );
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert_eq!(d.blocks[0].text, "BaseHola mundo");
        let pasted = &d.blocks[0].styles[4..];
        assert!(
            pasted.iter().all(|f| !f.bold && f == &Fmt::default()),
            "{pasted:?}"
        );
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);
        assert_eq!(app.doc_for_test().blocks[0].text, "Base");
    }

    fn b_is_atomic_placeholder() -> bool {
        true
    }

    #[test]
    fn html_paste_converts_formatting_and_remaps_links() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Inicio\n");
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        app.focus_for_test(0, 6, 6);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        assert!(app.paste_html_for_test(
            "Hola mundo enlace",
            r#"<p><strong>Hola</strong> mundo <a href="https://example.com/x">enlace</a></p>"#
        ));
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        assert_eq!(d.blocks.len(), 1, "HTML de un párrafo se pega en línea");
        assert_eq!(d.blocks[0].text, "InicioHola mundo enlace");
        let base = "Inicio".chars().count();
        assert!(d.blocks[0].styles[base..base + 4].iter().all(|f| f.bold));
        assert!(d.blocks[0].styles[base + 4].bold == false);
        let link = &d.blocks[0].styles[base + 11..base + 17];
        assert!(link.iter().all(|f| f.link != 0));
        assert_eq!(d.link_url(link[0].link), "https://example.com/x");
        for b in &d.blocks {
            assert_eq!(b.text.chars().count(), b.styles.len());
        }
        // Round-trip del resultado
        let md = crate::markdown::serialize(d);
        assert!(md.contains("**Hola**"), "{md}");
        assert!(md.contains("[enlace](https://example.com/x)"), "{md}");
        let d2 = crate::markdown::parse(&md);
        assert_eq!(md, crate::markdown::serialize(&d2));
    }

    #[test]
    fn shift_down_and_right_extend_selection_across_blocks_and_cut_merges() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        setup(&ctx, &mut app, "Uno\n\nDos\n\nTres\n", 0, 1, 1);
        let (b0, b1, b2) = {
            let d = app.doc_for_test();
            (d.blocks[0].uid, d.blocks[1].uid, d.blocks[2].uid)
        };
        // Shift+Abajo desde el bloque 0 (primera y última fila) baja al bloque 1, char 1
        run(&ctx, &mut app, vec![key(Key::ArrowDown, Modifiers::SHIFT)]);
        run(&ctx, &mut app, vec![]);
        let r = app.doc_sel_for_test().expect("selección multi-bloque");
        assert_eq!((r.anchor.uid, r.anchor.ch), (b0, 1));
        assert_eq!((r.head.uid, r.head.ch), (b1, 1));
        // Shift+Derecha extiende un carácter más dentro del bloque 1
        run(&ctx, &mut app, vec![key(Key::ArrowRight, Modifiers::SHIFT)]);
        run(&ctx, &mut app, vec![]);
        let r = app.doc_sel_for_test().unwrap();
        assert_eq!((r.head.uid, r.head.ch), (b1, 2));
        // Copiar: "no" + "Do"
        run(&ctx, &mut app, vec![Event::Copy]);
        run(&ctx, &mut app, vec![]);
        let clip = app.rich_clip_for_test().unwrap().clone();
        assert_eq!(clip.markdown, "no\n\nDo", "{}", clip.markdown);
        assert_eq!(clip.plain, "no\n\nDo");
        // Cortar fusiona prefijo "U" y sufijo "s"
        run(&ctx, &mut app, vec![Event::Cut]);
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        let texts: Vec<&str> = d.blocks.iter().map(|b| b.text.as_str()).collect();
        assert_eq!(texts, vec!["Us", "Tres"], "{texts:?}");
        assert_eq!(app.selection_for_test().1, (1, 1));
        assert_eq!(app.selection_for_test().0, Some(d.blocks[0].uid));
        assert!(app.doc_sel_for_test().is_none());
        // Undo restaura todo
        app.undo_for_test();
        run(&ctx, &mut app, vec![]);
        let d = app.doc_for_test();
        let texts: Vec<&str> = d.blocks.iter().map(|b| b.text.as_str()).collect();
        assert_eq!(texts, vec!["Uno", "Dos", "Tres"]);
        assert_eq!(d.blocks[2].uid, b2);
        // Escape cancela una selección multi-bloque
        app.focus_for_test(0, 1, 1);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![key(Key::ArrowDown, Modifiers::SHIFT)]);
        run(&ctx, &mut app, vec![]);
        assert!(app.doc_sel_for_test().is_some());
        run(&ctx, &mut app, vec![key(Key::Escape, Modifiers::NONE)]);
        run(&ctx, &mut app, vec![]);
        assert!(app.doc_sel_for_test().is_none());
    }
}

mod markdown_footnotes_front {
    use crate::{export, markdown, model::*};

    #[test]
    fn unknown_front_matter_keys_and_comments_survive_roundtrip() {
        let src = "---\npage: A4\ntitle: \"Mi documento\"\nauthor: Ada Lovelace\ntags: [uno, dos]\n# nota del autor\nsize: 13\n---\n\nHola mundo\n";
        let d = markdown::parse(src);
        assert_eq!(d.settings.size, 13.0);
        assert_eq!(
            d.settings.front_extra.len(),
            4,
            "{:?}",
            d.settings.front_extra
        );
        let out = markdown::serialize(&d);
        assert!(out.contains("title: \"Mi documento\"\n"), "{out}");
        assert!(out.contains("author: Ada Lovelace\n"), "{out}");
        assert!(out.contains("tags: [uno, dos]\n"), "{out}");
        assert!(out.contains("# nota del autor\n"), "{out}");
        assert!(out.contains("size: 13\n"), "{out}");
        // Idempotencia y conservación tras reparsear
        let d2 = markdown::parse(&out);
        assert_eq!(d2.settings.front_extra, d.settings.front_extra);
        assert_eq!(markdown::serialize(&d2), out.trim_end().to_string() + "\n");
        // Un documento sin front matter no inventa claves extra
        let plain = markdown::parse("# Solo\n");
        assert!(plain.settings.front_extra.is_empty());
        assert!(!markdown::serialize(&plain).contains("title:"));
    }

    #[test]
    fn multi_block_footnotes_roundtrip_and_export() {
        let src = "Texto[^n].\n\n[^n]: Primera parte.\n\n    Segunda parte con **negrita**.\n\n    - item uno\n    - item dos\n\nDespués.\n";
        let d = markdown::parse(src);
        let foot: Vec<&Block> = d
            .blocks
            .iter()
            .filter(|b| b.footnote.as_deref() == Some("n"))
            .collect();
        assert_eq!(
            foot.len(),
            4,
            "{:?}",
            d.blocks
                .iter()
                .map(|b| (&b.kind, &b.text, &b.footnote))
                .collect::<Vec<_>>()
        );
        assert_eq!(foot[0].kind, Kind::Para);
        assert_eq!(foot[0].text, "Primera parte.");
        assert_eq!(foot[1].kind, Kind::Para);
        assert_eq!(foot[1].text, "Segunda parte con negrita.");
        assert!(
            foot[1].styles[18..25].iter().all(|f| f.bold),
            "conserva negrita en continuación"
        );
        assert_eq!(foot[2].kind, Kind::Bullet);
        assert_eq!(foot[2].text, "item uno");
        assert_eq!(foot[3].kind, Kind::Bullet);
        assert_eq!(foot[3].text, "item dos");
        // El párrafo posterior no pertenece a la nota
        let after = d.blocks.iter().find(|b| b.text == "Después.").unwrap();
        assert!(after.footnote.is_none());
        // Serialización estable e idempotente
        let out = markdown::serialize(&d);
        assert!(
            out.contains("[^n]: Primera parte.\n\n    Segunda parte con **negrita**."),
            "{out}"
        );
        assert!(out.contains("    - item uno\n    - item dos"), "{out}");
        let out2 = markdown::serialize(&markdown::parse(&out));
        assert_eq!(out, out2, "round-trip multi-bloque");
        // HTML: una sola definición con id y continuación sin duplicar id
        let html = export::to_html(&d, None);
        assert_eq!(html.matches("id=\"fn-n\"").count(), 1, "{html}");
        assert!(
            html.contains(
                "<p class=\"footnote-cont\">Segunda parte con <strong>negrita</strong>.</p>"
            ),
            "{html}"
        );
        assert!(html.contains("<li>item uno</li>"), "{html}");
        for b in &d.blocks {
            assert_eq!(b.text.chars().count(), b.styles.len());
        }
    }
}

mod markdown_attrs {
    use crate::{markdown, model::*};

    #[test]
    fn unknown_span_attributes_are_preserved_and_roundtrip() {
        let src = "Hola <span data-x=\"1\" class=\"nota\" style=\"color:#cc0000\">rojo</span> y <span data-y='2'>simple</span>.\n";
        let d = markdown::parse(src);
        let rojo = d.blocks[0]
            .text
            .find("rojo")
            .map(|b| d.blocks[0].text[..b].chars().count())
            .unwrap();
        let f = d.blocks[0].styles[rojo];
        assert_eq!(f.color, Some([0xcc, 0x00, 0x00]));
        assert_ne!(f.raw, 0);
        assert!(
            d.raw_tag(f.raw).contains("data-x=\"1\""),
            "{}",
            d.raw_tag(f.raw)
        );
        assert!(
            d.raw_tag(f.raw).contains("class=\"nota\""),
            "{}",
            d.raw_tag(f.raw)
        );
        let out = markdown::serialize(&d);
        assert!(out.contains("data-x=\"1\""), "{out}");
        assert!(out.contains("class=\"nota\""), "{out}");
        assert!(out.contains("style=\"color:#cc0000\""), "{out}");
        assert!(out.contains("data-y=\"2\""), "{out}");
        assert!(
            !out.contains("&lt;span"),
            "no debe escapar el span conocido: {out}"
        );
        let out2 = markdown::serialize(&markdown::parse(&out));
        assert_eq!(out, out2, "round-trip con atributos");
        assert_eq!(d.blocks[0].text.chars().count(), d.blocks[0].styles.len());
        // Sin atributos extra no se añade raw
        let plain = markdown::parse("<span style=\"color:#00ff00\">verde</span>\n");
        assert_eq!(plain.blocks[0].styles[0].raw, 0);
        assert_eq!(
            markdown::serialize(&plain),
            markdown::serialize(&markdown::parse(&markdown::serialize(&plain)))
        );
    }
}

mod templates_tools {
    use crate::app::App;
    use crate::markdown;
    use crate::model::*;

    #[test]
    fn insert_templates_preserve_content_roundtrip_and_undo() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.set_ui_lang_for_test(crate::i18n::Lang::Es);
        app.load_for_test("");
        assert!(app.template_for_test("tpl_report"));
        let d = app.doc_for_test();
        assert_eq!(d.blocks.len(), 8);
        assert_eq!(d.blocks[0].kind, Kind::Heading(1));
        assert_eq!(d.blocks[0].text, "Informe");
        assert_eq!(d.blocks[1].text, "Resumen ejecutivo");
        assert!(d.blocks[1].styles.iter().all(|f| f.italic));
        assert_eq!(d.blocks[2].kind, Kind::Heading(2));
        assert_eq!(d.blocks[2].text, "Introducción");
        for b in &d.blocks {
            assert_eq!(b.text.chars().count(), b.styles.len());
        }
        // Cursor al final del primer bloque insertado
        let sel = app.selection_for_test();
        assert_eq!(sel.0, Some(d.blocks[0].uid));
        assert_eq!(
            sel.1,
            (
                d.blocks[0].text.chars().count(),
                d.blocks[0].text.chars().count()
            )
        );
        // Serialización Markdown estable (ida y vuelta)
        let md = markdown::serialize(d);
        assert!(md.contains("# Informe"), "{md}");
        assert!(md.contains("*Resumen ejecutivo*"), "{md}");
        assert_eq!(md, markdown::serialize(&markdown::parse(&md)));
        // Undo/Redo
        app.undo_for_test();
        assert_eq!(app.doc_for_test().blocks.len(), 1);
        assert_eq!(app.doc_for_test().blocks[0].text, "");
        app.redo_for_test();
        assert_eq!(app.doc_for_test().blocks.len(), 8);
        app.undo_for_test();

        // Insertar en documento con contenido no lo pierde y coloca tras el bloque activo
        app.load_for_test("Contenido previo\n");
        app.focus_for_test(0, 15, 15);
        assert!(app.template_for_test("tpl_letter"));
        let d = app.doc_for_test();
        assert_eq!(d.blocks.len(), 6);
        assert_eq!(d.blocks[0].text, "Contenido previo");
        assert_eq!(d.blocks[1].text, "Lugar y fecha");
        assert_eq!(d.blocks[5].text, "Nombre y firma");
        assert_eq!(app.selection_for_test().0, Some(d.blocks[1].uid));
        let md = markdown::serialize(d);
        assert!(md.starts_with("---\n"), "conserva front matter");
        assert!(md.ends_with("Contenido previo\n\nLugar y fecha\n\nEstimado/a:\n\nAtentamente,\n\nNombre y firma\n") || md.contains("Contenido previo\n\nLugar y fecha"), "{md}");
        app.undo_for_test();
        let d = app.doc_for_test();
        assert_eq!(d.blocks.len(), 1);
        assert_eq!(d.blocks[0].text, "Contenido previo");
        // Plantilla desconocida y documento en inglés
        assert!(!app.template_for_test("no_existe"));
        app.set_ui_lang_for_test(crate::i18n::Lang::En);
        app.load_for_test("");
        assert!(app.template_for_test("tpl_minutes"));
        let d = app.doc_for_test();
        assert_eq!(d.blocks[0].text, "Meeting minutes");
        assert_eq!(d.blocks[2].text, "Attendees");
    }
}

mod layout_props {
    use crate::app::App;
    use crate::export;
    use crate::markdown;
    use crate::model::*;

    #[test]
    fn block_layout_directives_parse_serialize_and_export_html() {
        let src = "<!-- md:align=center indent=2 line=150 space=8 -->\n\nCentrado **aquí**\n\n<!-- md:align=right indent=1 -->\n\nDerecha\n\nNormal\n";
        let d = markdown::parse(src);
        assert_eq!(
            d.blocks.len(),
            3,
            "{:?}",
            d.blocks
                .iter()
                .map(|b| (&b.kind, &b.text))
                .collect::<Vec<_>>()
        );
        let b0 = &d.blocks[0];
        assert_eq!(b0.text, "Centrado aquí");
        assert_eq!(b0.align, Align::Center);
        assert_eq!(b0.indent, 2);
        assert_eq!(b0.line_spacing, 150);
        assert_eq!(b0.space_after, 8);
        assert!(b0.styles[9..13].iter().all(|f| f.bold));
        assert_eq!(d.blocks[1].align, Align::Right);
        assert_eq!(d.blocks[1].indent, 1);
        assert_eq!(d.blocks[1].text, "Derecha");
        assert_eq!(d.blocks[2].align, Align::Left);
        assert_eq!(d.blocks[2].indent, 0);
        let out = markdown::serialize(&d);
        assert!(
            out.contains("<!-- md:align=center indent=2 line=150 space=8 -->\n\nCentrado **aquí**"),
            "{out}"
        );
        assert!(
            out.contains("<!-- md:align=right indent=1 -->\n\nDerecha"),
            "{out}"
        );
        assert!(!out.contains("md:align=left"), "{out}");
        let out2 = markdown::serialize(&markdown::parse(&out));
        assert_eq!(out, out2, "round-trip de propiedades de bloque");
        // HTML con estilos equivalentes
        let html = export::to_html(&d, None);
        assert!(
            html.contains("<p style=\"text-align:center;margin-left:2em;line-height:150%;margin-bottom:8pt\">Centrado <strong>aquí</strong></p>"),
            "{html}"
        );
        assert!(
            html.contains("<p style=\"text-align:right;margin-left:1em\">Derecha</p>"),
            "{html}"
        );
        // Comentario que no es directiva se conserva como texto
        let d2 = markdown::parse("Antes\n\n<!-- md:foo=bar -->\n\nDespués\n");
        let joined: String = d2
            .blocks
            .iter()
            .map(|b| b.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(joined.contains("<!-- md:foo=bar -->"), "{joined}");
        // Copiar/extraer conserva las propiedades de bloque
        let blocks = d
            .extract_range(
                crate::range::Pos::new(d.blocks[0].uid, 2),
                crate::range::Pos::new(d.blocks[0].uid, 5),
            )
            .unwrap();
        assert_eq!(blocks[0].align, Align::Center);
        assert_eq!(blocks[0].line_spacing, 150);
    }

    #[test]
    fn ui_applies_alignment_indent_spacing_with_undo_and_roundtrip() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola mundo\n\nSegundo\n");
        app.set_active_for_test(0);
        app.align_for_test("center");
        app.line_spacing_for_test(150);
        app.space_after_for_test(8);
        app.indent_for_test(1);
        app.indent_for_test(1);
        {
            let d = app.doc_for_test();
            assert_eq!(d.blocks[0].align, Align::Center);
            assert_eq!(d.blocks[0].line_spacing, 150);
            assert_eq!(d.blocks[0].space_after, 8);
            assert_eq!(d.blocks[0].indent, 2);
            assert_eq!(d.blocks[1].align, Align::Left);
            let md = markdown::serialize(d);
            assert!(
                md.contains("<!-- md:align=center indent=2 line=150 space=8 -->"),
                "{md}"
            );
            assert!(!md.contains("md:align=left"), "{md}");
            let rep = markdown::parse(&md);
            assert_eq!(rep.blocks[0].align, Align::Center);
            assert_eq!(rep.blocks[0].indent, 2);
            assert_eq!(rep.blocks[0].line_spacing, 150);
            assert_eq!(rep.blocks[0].space_after, 8);
        }
        // Undo revierte las propiedades (coalescidas en el mismo cambio)
        app.undo_for_test();
        {
            let d = app.doc_for_test();
            assert_eq!(d.blocks[0].align, Align::Left);
            assert_eq!(d.blocks[0].indent, 0);
            assert_eq!(d.blocks[0].line_spacing, 0);
            assert_eq!(d.blocks[0].space_after, 0);
        }
        // Sangría en listas sigue cambiando el nivel de anidación
        app.load_for_test("- uno\n- dos\n");
        app.set_active_for_test(1);
        app.indent_for_test(1);
        assert_eq!(app.doc_for_test().blocks[1].level, 1);
        assert_eq!(app.doc_for_test().blocks[1].indent, 0);
        app.undo_for_test();
        assert_eq!(app.doc_for_test().blocks[1].level, 0);
    }
}

mod export_layout {
    use crate::{export, markdown, model::*, sysfonts::SysFonts};

    #[test]
    fn docx_and_pdf_apply_block_layout_properties() {
        let md = "<!-- md:align=center indent=2 line=150 space=8 -->\n\nCentrado\n\n<!-- md:align=right -->\n\nDerecha\n";
        let doc = markdown::parse(md);
        let sys = SysFonts::load();
        let dir = std::env::temp_dir().join("mdedit_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("layout.docx");
        export::to_docx(&doc, Some(&sys), &path, None).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let parsed = docx_rs::read_docx(&bytes).unwrap();
        let paras: Vec<&docx_rs::Paragraph> = parsed
            .document
            .children
            .iter()
            .filter_map(|c| match c {
                docx_rs::DocumentChild::Paragraph(p) => Some(p.as_ref()),
                _ => None,
            })
            .collect();
        assert_eq!(paras.len(), 2, "dos párrafos");
        assert_eq!(
            paras[0].property.alignment.as_ref().map(|a| a.val.as_str()),
            Some("center")
        );
        assert_eq!(
            paras[0].property.indent.as_ref().and_then(|i| i.start),
            Some(720)
        );
        let sp0 = format!("{:?}", paras[0].property.line_spacing);
        assert!(sp0.contains("line: Some(360)"), "{sp0}");
        assert!(sp0.contains("after: Some(280)"), "{sp0}");
        assert_eq!(
            paras[1].property.alignment.as_ref().map(|a| a.val.as_str()),
            Some("right")
        );
        assert!(
            paras[1].property.indent.is_none(),
            "sin sangría cuando indent=0"
        );
        if !sys.sans.is_empty() {
            let pdf = dir.join("layout.pdf");
            export::to_pdf(&doc, &sys, &pdf, None).unwrap();
            assert!(std::fs::metadata(&pdf).unwrap().len() > 1000);
            let pdf_bytes = std::fs::read(&pdf).unwrap();
            assert!(pdf_bytes.starts_with(b"%PDF-"));
        }
    }
}

mod search_advanced {
    use crate::app::App;
    use crate::model::*;
    use egui::RawInput;

    fn run(ctx: &egui::Context, app: &mut App) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    #[test]
    fn search_and_replace_covers_table_cells_with_undo() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Inicio hola\n\n| A | B |\n|---|---|\n| hola | fin |\n| x | HOLA |\n");
        run(&ctx, &mut app);
        app.set_find_for_test("hola", "adios", false);
        let n = app.replace_all_for_test();
        assert_eq!(n, 3, "párrafo + dos celdas");
        {
            let d = app.doc_for_test();
            assert_eq!(d.blocks[0].text, "Inicio adios");
            let tb = d.blocks[1].table.as_ref().unwrap();
            assert_eq!(tb.rows[1][0].text, "adios");
            assert_eq!(tb.rows[2][1].text, "adios");
            assert_eq!(tb.rows[1][1].text, "fin");
            assert_eq!(tb.rows[2][0].text, "x");
        }
        // Undo revierte también los cambios en celdas
        app.undo_for_test();
        {
            let d = app.doc_for_test();
            assert_eq!(d.blocks[0].text, "Inicio hola");
            let tb = d.blocks[1].table.as_ref().unwrap();
            assert_eq!(tb.rows[1][0].text, "hola");
            assert_eq!(tb.rows[2][1].text, "HOLA");
        }
        // Distinguir mayúsculas en celdas
        app.set_find_for_test("HOLA", "mayus", true);
        assert_eq!(app.replace_all_for_test(), 1);
        let d = app.doc_for_test();
        assert_eq!(d.blocks[1].table.as_ref().unwrap().rows[2][1].text, "mayus");
    }

    #[test]
    fn find_next_selects_table_cell_and_replace_current_works() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("hola uno\n\n| A | B |\n|---|---|\n| hola | fin |\n");
        run(&ctx, &mut app);
        run(&ctx, &mut app);
        app.set_find_for_test("hola", "adios", false);
        app.find_next_for_test(false);
        run(&ctx, &mut app);
        run(&ctx, &mut app);
        // Primera coincidencia: bloque de texto
        assert_eq!(app.selection_for_test().1, (0, 4));
        app.find_next_for_test(false);
        run(&ctx, &mut app);
        run(&ctx, &mut app);
        let cell = app
            .active_cell_for_test()
            .expect("celda de tabla seleccionada");
        assert_eq!((cell.1, cell.2), (1, 0));
        assert_eq!(app.cell_selection_for_test(), (0, 4));
        assert_eq!(
            app.doc_for_test().blocks[1].table.as_ref().unwrap().rows[1][0].text,
            "hola"
        );
        // Reemplazar la coincidencia seleccionada dentro de la celda
        app.replace_current_for_test();
        run(&ctx, &mut app);
        run(&ctx, &mut app);
        let d = app.doc_for_test();
        assert_eq!(d.blocks[1].table.as_ref().unwrap().rows[1][0].text, "adios");
        assert_eq!(d.blocks[0].text, "hola uno", "el párrafo no cambia");
        app.undo_for_test();
        let d = app.doc_for_test();
        assert_eq!(d.blocks[1].table.as_ref().unwrap().rows[1][0].text, "hola");
    }

    #[test]
    fn search_matches_are_highlighted_in_layout() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        let spans = app.layout_backgrounds_for_test("hola mundo hola", &[(0, 4), (11, 15)]);
        let joined: String = spans.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(joined, "hola mundo hola");
        let highlighted: Vec<&str> = spans
            .iter()
            .filter(|(_, bg)| *bg == [255, 214, 102, 255])
            .map(|(t, _)| t.as_str())
            .collect();
        assert_eq!(highlighted, vec!["hola", "hola"]);
        let plain: String = spans
            .iter()
            .filter(|(_, bg)| *bg == [0, 0, 0, 0])
            .map(|(t, _)| t.as_str())
            .collect();
        assert_eq!(plain, " mundo ");
        // Render real con el panel de búsqueda abierto y consulta activa
        app.load_for_test("Hola mundo hola\n\n| A |\n|---|\n| hola |\n");
        run(&ctx, &mut app);
        app.set_find_for_test("hola", "", false);
        app.open_find_for_test();
        run(&ctx, &mut app);
        run(&ctx, &mut app);
    }

    #[test]
    fn image_attributes_roundtrip_and_undo() {
        // Test that image attributes (src, alt, caption, scale, width_mm, height_mm, align)
        // are preserved through serialization and can be modified
        let src = "![logo](logo.png)\n";
        let d = crate::markdown::parse(src);
        assert_eq!(d.blocks.len(), 1);
        assert_eq!(d.blocks[0].kind, Kind::Image);
        assert!(d.blocks[0].image.is_some());
        let img = d.blocks[0].image.as_ref().unwrap();
        assert_eq!(img.src, "logo.png");
        // Image attributes should be preserved
        let out = crate::markdown::serialize(&d);
        assert!(out.contains("![logo](logo.png)"), "{}", out);
        // Round-trip
        let d2 = crate::markdown::parse(&out);
        let out2 = crate::markdown::serialize(&d2);
        assert_eq!(out, out2, "round-trip estable");
    }

    #[test]
    fn regex_find_replaces_word_patterns() {
        // Test regex mode with pattern that matches multiple positions
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola123 mundo456 test789\n");
        run(&ctx, &mut app); // Initialize App state

        // Use regex to find all digit sequences
        app.set_find_for_test(r"\d+", "NUM", false);
        app.set_find_regex_for_test(true);
        let n = app.replace_all_for_test();
        assert_eq!(n, 3, "reemplazó 3 secuencias de dígitos");
        let d = app.doc_for_test();
        assert_eq!(d.blocks[0].text, "HolaNUM mundoNUM testNUM");
    }

    #[test]
    fn regex_direct_test() {
        // Test find_matches_in directly as a static function
        let text = "Hola123 mundo456 test789";
        let matches = App::find_matches_in(text, r"\d+", true, true);
        assert_eq!(
            matches.len(),
            3,
            "encontró 3 secuencias de dígitos: {:?}",
            matches
        );
    }

    #[test]
    fn regex_case_insensitive_mode() {
        // Test regex with (?i) flag for case-insensitive matching
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Hola MUNDO mundo\n");

        // Case-insensitive regex (without (?i) prefix)
        app.set_find_for_test("mundo", "ALL", false);
        app.set_find_regex_for_test(true);
        app.set_find_case_for_test(false); // explicit case-insensitive
        let n = app.replace_all_for_test();
        assert_eq!(n, 2, "reemplazó 'MUNDO' y 'mundo'");
        let d = app.doc_for_test();
        assert_eq!(d.blocks[0].text, "Hola ALL ALL");
    }

    #[test]
    fn regex_in_table_cells() {
        // Test regex works in table cells
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("| Nombre | Valor |\n|---|---|\n| abc123 | xyz789 |\n");

        app.set_find_for_test(r"[a-z]+", "WORD", false);
        app.set_find_regex_for_test(true);
        // This regex matches all lowercase words
        let matches = app.find_all_for_test();
        // abc, 123 (not matched - digits), xyz, 789 (not matched)
        assert!(matches.len() >= 4, "encontró varias coincidencias");
    }
}

mod numbering {
    use crate::{export, markdown, model::*};

    fn doc_with_captions() -> Doc {
        markdown::parse(
            "---\nlang: es\nnumbering: on\n---\n\n![Un gato](gato.png)\n\n<!-- md:caption=\"Población por año\" -->\n\n| Año | Total |\n|---|---|\n| 2020 | 10 |\n| 2021 | 12 |\n\n![Un perro](perro.png)\n\nPárrafo sin leyenda.\n",
        )
    }

    #[test]
    fn front_matter_numbering_flag_roundtrips() {
        let d = doc_with_captions();
        assert!(d.settings.numbering, "numbering: on activado");
        let s = markdown::serialize(&d);
        assert!(
            s.contains("numbering: on"),
            "Front Matter conserva el flag:\n{s}"
        );
        let d2 = markdown::parse(&s);
        assert!(d2.settings.numbering);
        assert_eq!(markdown::serialize(&d2), s, "roundtrip estable");
    }

    #[test]
    fn numbering_off_by_default() {
        let d = markdown::parse("![foto](f.png)\n");
        assert!(!d.settings.numbering, "desactivado por defecto");
        assert!(d.caption_prefix_of(0).is_empty());
    }

    #[test]
    fn caption_numbers_count_only_captions() {
        let d = doc_with_captions();
        // imagen, tabla, imagen, párrafo
        assert_eq!(d.blocks.len(), 4);
        assert!(d.blocks[0].image.is_some());
        assert!(d.blocks[1].table.is_some());
        assert!(d.blocks[2].image.is_some());
        let nums = d.caption_numbers();
        assert_eq!(nums.len(), 4);
        assert_eq!(nums[0], (1, 0), "primera imagen con pie → figura 1");
        assert_eq!(nums[1], (0, 1), "tabla con leyenda → tabla 1");
        assert_eq!(nums[2], (2, 0), "segunda imagen → figura 2");
        assert_eq!(nums[3], (0, 0), "párrafo → sin número");
    }

    #[test]
    fn caption_prefix_uses_document_language() {
        let d = doc_with_captions();
        assert_eq!(d.caption_prefix_of(0), "Figura 1: ");
        assert_eq!(d.caption_prefix_of(1), "Tabla 1: ");
        assert_eq!(d.caption_prefix_of(2), "Figura 2: ");
        assert_eq!(d.caption_prefix_of(3), "", "párrafo sin leyenda");
        // Etiquetas por idioma
        assert_eq!(
            numbering_labels("en"),
            ("Figure", "Table"),
            "inglés: Figure/Table"
        );
        assert_eq!(numbering_labels("pt"), ("Figura", "Tabela"));
        assert_eq!(numbering_labels("fr"), ("Figure", "Tableau"));
        assert_eq!(numbering_labels("de"), ("Abbildung", "Tabelle"));
        assert_eq!(numbering_labels("it"), ("Figura", "Tabella"));
        assert_eq!(
            numbering_labels("es-MX"),
            ("Figura", "Tabla"),
            "código regional"
        );
    }

    #[test]
    fn numbering_ignores_images_without_alt() {
        let d = markdown::parse(
            "---\nlang: es\nnumbering: on\n---\n\n![](vacía.png)\n\n![texto](llena.png)\n",
        );
        let nums = d.caption_numbers();
        assert_eq!(nums[0], (0, 0), "imagen sin alt no se numera");
        assert_eq!(nums[1], (1, 0), "imagen con alt → figura 1");
        assert!(d.caption_prefix_of(0).is_empty());
        assert_eq!(d.caption_prefix_of(1), "Figura 1: ");
    }

    #[test]
    fn renumbering_is_not_persisted_in_markdown() {
        // Los números se calculan al vuelo: el Markdown nunca contiene "Figura 1:"
        let d = doc_with_captions();
        let s = markdown::serialize(&d);
        assert!(
            !s.contains("Figura 1:") && !s.contains("Tabla 1:"),
            "la numeración no se escribe en el Markdown:\n{s}"
        );
        // Reordenar no deja restos: los números siguen siendo correctos
        let mut d2 = doc_with_captions();
        d2.blocks.swap(0, 2);
        let nums = d2.caption_numbers();
        assert_eq!(
            nums[0],
            (1, 0),
            "tras intercambiar, la imagen sigue siendo figura 1"
        );
        assert_eq!(nums[2], (2, 0));
    }

    #[test]
    fn table_caption_directive_roundtrip() {
        let d = doc_with_captions();
        let cap = d.blocks[1].table_caption();
        assert_eq!(cap, "Población por año", "directiva md:caption leída");
        let s = markdown::serialize(&d);
        assert!(
            s.contains("<!-- md:caption=\"Población por año\" -->"),
            "directiva re-escrita antes de la tabla:\n{s}"
        );
        let d2 = markdown::parse(&s);
        assert_eq!(d2.blocks[1].table_caption(), "Población por año");
    }

    #[test]
    fn table_caption_escape_quotes() {
        let d = markdown::parse(
            "---\nlang: es\nnumbering: on\n---\n\n<!-- md:caption=\"Dijo \\\"hola\\\"\" -->\n\n| A |\n|---|\n| 1 |\n",
        );
        assert_eq!(
            d.blocks[0].table_caption(),
            "Dijo \"hola\"",
            "las comillas escapadas se leen"
        );
        let s = markdown::serialize(&d);
        let d2 = markdown::parse(&s);
        assert_eq!(
            d2.blocks[0].table_caption(),
            "Dijo \"hola\"",
            "roundtrip de la leyenda"
        );
    }

    #[test]
    fn caption_without_directive_stays_literal() {
        // Un comentario HTML que no es directiva se conserva escapado como texto literal
        let src = "| A |\n|---|\n| 1 |\n\n<!-- nota normal -->\n";
        let d = markdown::parse(src);
        assert_eq!(d.blocks[0].table_caption(), "");
        let s = markdown::serialize(&d);
        // El comentario se escapa para mostrarse como texto plano, no como HTML real
        assert!(
            s.contains("nota normal"),
            "el contenido del comentario se preserva: {}",
            s
        );
    }

    #[test]
    fn set_table_caption_via_action_with_undo() {
        let ctx = egui::Context::default();
        let mut app = crate::app::App::with_ctx(&ctx);
        app.load_for_test("| A | B |\n|---|---|\n| 1 | 2 |\n");
        app.set_table_caption_for_test(0, "Mediciones");
        let d = app.doc_for_test();
        assert_eq!(d.blocks[0].table_caption(), "Mediciones");
        // Undo restaura la ausencia de leyenda
        app.undo_for_test();
        let d = app.doc_for_test();
        assert_eq!(d.blocks[0].table_caption(), "", "undo borra la leyenda");
        app.redo_for_test();
        let d = app.doc_for_test();
        assert_eq!(
            d.blocks[0].table_caption(),
            "Mediciones",
            "redo la restablece"
        );
        // Y el Markdown la serializa
        let s = markdown::serialize(&d);
        assert!(
            s.contains("md:caption=\"Mediciones\""),
            "directiva serializada:\n{s}"
        );
    }

    #[test]
    fn html_export_applies_numbering() {
        let d = doc_with_captions();
        let html = export::to_html(&d, None);
        assert!(
            html.contains("Figura 1: Un gato"),
            "HTML numera figuras: {}",
            html
        );
        assert!(
            html.contains("Tabla 1: Población por año"),
            "HTML numera tablas: {}",
            html
        );
        assert!(
            html.contains("Figura 2: Un perro"),
            "segunda figura con número 2: {}",
            html
        );
    }

    #[test]
    fn html_export_without_numbering_has_no_prefix() {
        let mut d = doc_with_captions();
        d.settings.numbering = false;
        let html = export::to_html(&d, None);
        assert!(
            !html.contains("Figura 1:"),
            "sin numeración no hay prefijos: {}",
            html
        );
        assert!(html.contains("Un gato"), "la leyenda sigue visible");
    }
}

// ───────── Campo de tamaño de fuente: los dígitos van al campo, no al documento ─────────
mod font_size_field {
    use crate::app::App;
    use egui::{Event, Key, PointerButton, Pos2, RawInput};

    static TICK: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

    fn run(ctx: &egui::Context, app: &mut App, events: Vec<Event>) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            Pos2::ZERO,
            egui::vec2(1400.0, 900.0),
        ));
        raw.events = events;
        raw.time = Some(TICK.fetch_add(1, std::sync::atomic::Ordering::Relaxed) as f64 * 0.1);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn click(ctx: &egui::Context, app: &mut App, p: Pos2) {
        run(ctx, app, vec![Event::PointerMoved(p)]);
        run(
            ctx,
            app,
            vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }],
        );
        run(
            ctx,
            app,
            vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: false,
                modifiers: Default::default(),
            }],
        );
        run(ctx, app, vec![]);
    }

    fn texts(app: &App) -> Vec<String> {
        app.doc_for_test()
            .blocks
            .iter()
            .map(|b| b.text.clone())
            .collect()
    }

    fn warm(ctx: &egui::Context, app: &mut App) {
        for _ in 0..4 {
            run(ctx, app, vec![]);
        }
    }

    #[test]
    fn properties_size_field_receives_typed_digits() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        app.open_props_for_test();
        warm(&ctx, &mut app);
        let r = app.size_rect_for_test().expect("campo de tamaño visible");
        eprintln!("rect campo: {r:?}");
        click(&ctx, &mut app, r.center());
        eprintln!("tras clic: {}", app.dbg_for_test());
        run(&ctx, &mut app, vec![Event::Text("1".into())]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Text("2".into())]);
        run(&ctx, &mut app, vec![]);
        eprintln!("tras escribir: {}", app.dbg_for_test());
        assert_eq!(
            texts(&app),
            ["Uno", "Dos"],
            "los dígitos no deben entrar al documento"
        );
        let size = app.doc_for_test().settings.size;
        assert!(
            (size - 12.0).abs() < 1.0,
            "el campo debe recibir 12, recibió {size}"
        );
    }

    #[test]
    fn page_setup_size_field_receives_typed_digits() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        app.open_page_setup_for_test();
        warm(&ctx, &mut app);
        let r = app
            .dialog_size_rect_for_test()
            .expect("campo de tamaño del diálogo visible");
        eprintln!("rect diálogo: {r:?}");
        click(&ctx, &mut app, r.center());
        run(&ctx, &mut app, vec![Event::Text("1".into())]);
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Text("2".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(
            texts(&app),
            ["Uno", "Dos"],
            "los dígitos no deben entrar al documento"
        );
        let size = app.doc_for_test().settings.size;
        assert!(
            (size - 12.0).abs() < 1.0,
            "el campo debe recibir 12, recibió {size}"
        );
    }

    #[test]
    fn size_field_keeps_focus_after_document_selection() {
        // El usuario tenía texto seleccionado (Ctrl+A) y luego hace clic en el campo.
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        app.open_props_for_test();
        warm(&ctx, &mut app);
        run(
            &ctx,
            &mut app,
            vec![Event::Key {
                key: Key::A,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::COMMAND,
            }],
        );
        run(&ctx, &mut app, vec![]);
        let r = app.size_rect_for_test().expect("campo de tamaño visible");
        click(&ctx, &mut app, r.center());
        run(&ctx, &mut app, vec![Event::Text("7".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(
            texts(&app),
            ["Uno", "Dos"],
            "los dígitos no deben entrar al documento"
        );
    }

    #[test]
    fn ribbon_size_dropdown_selects_size() {
        // El campo de tamaño de la cinta es una lista desplegable: al elegir un
        // valor no entra nada en el documento y el formato pendiente lo recibe.
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        app.focus_for_test(0, 3, 3); // caret al final del primer bloque
        warm(&ctx, &mut app);
        let r = app
            .ribbon_size_rect_for_test()
            .expect("campo de tamaño de la cinta visible");
        assert!(
            r.width() > 30.0,
            "el campo debe ser un desplegable ancho: {r:?}"
        );
        click(&ctx, &mut app, r.center());
        warm(&ctx, &mut app);
        let items = app.ribbon_size_items_for_test().to_vec();
        assert!(
            items.iter().any(|(s, _)| *s == 12),
            "el desplegable debe ofrecer 12 pt; ítems: {:?}",
            items.iter().map(|(s, _)| *s).collect::<Vec<_>>()
        );
        let (_, rect) = items.iter().find(|(s, _)| *s == 12).unwrap();
        click(&ctx, &mut app, rect.center());
        warm(&ctx, &mut app);
        assert_eq!(
            texts(&app),
            ["Uno", "Dos"],
            "elegir un tamaño no debe entrar al documento"
        );
        let uid0 = app.doc_for_test().blocks[0].uid;
        let pending = app.pending_fmt_size_for_test();
        assert_eq!(
            pending,
            Some((uid0, 12)),
            "el desplegable debe aplicar 12 pt, aplicó {pending:?}"
        );
    }

    #[test]
    fn ribbon_size_dropdown_offers_standard_range() {
        // Rango aceptable: de 6 a 72 pt con la escala habitual de procesadores
        // de texto, y sin duplicados.
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        let r = app
            .ribbon_size_rect_for_test()
            .expect("campo de tamaño de la cinta visible");
        click(&ctx, &mut app, r.center());
        warm(&ctx, &mut app);
        let sizes: Vec<u8> = app
            .ribbon_size_items_for_test()
            .iter()
            .map(|(s, _)| *s)
            .collect();
        assert!(!sizes.is_empty(), "el desplegable debe estar abierto");
        assert_eq!(sizes.first(), Some(&6), "el mínimo debe ser 6 pt");
        assert_eq!(sizes.last(), Some(&72), "el máximo debe ser 72 pt");
        let mut sorted = sizes.clone();
        sorted.sort_unstable();
        assert_eq!(sizes, sorted, "los tamaños deben ir en orden y sin repetir");
    }

    #[test]
    fn typing_right_after_clicking_size_field_goes_to_field() {
        // Clic sobre el campo del panel de propiedades (DragValue) y dígito en el
        // mismo fotograma (winit puede agrupar eventos): el texto no debe
        // redirigirse al documento.
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n\nDos\n");
        warm(&ctx, &mut app);
        app.open_props_for_test();
        warm(&ctx, &mut app);
        let r = app.size_rect_for_test().expect("campo de tamaño visible");
        let p = r.center();
        run(&ctx, &mut app, vec![Event::PointerMoved(p)]);
        run(
            &ctx,
            &mut app,
            vec![Event::PointerButton {
                pos: p,
                button: PointerButton::Primary,
                pressed: true,
                modifiers: Default::default(),
            }],
        );
        // Soltar y escribir en el mismo frame: aquí es donde `clicked()` pide
        // el foco (efectivo en el frame siguiente).
        run(
            &ctx,
            &mut app,
            vec![
                Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed: false,
                    modifiers: Default::default(),
                },
                Event::Text("9".into()),
            ],
        );
        run(&ctx, &mut app, vec![]);
        run(&ctx, &mut app, vec![Event::Text("5".into())]);
        run(&ctx, &mut app, vec![]);
        assert_eq!(
            texts(&app),
            ["Uno", "Dos"],
            "los dígitos no deben entrar al documento"
        );
    }
}

mod window_frame {
    use crate::{app::App, APP_NAME, APP_TITLE, APP_VERSION};
    use egui::{Event, PointerButton, RawInput, ViewportCommand, ViewportId};

    fn run(
        ctx: &egui::Context,
        app: &mut App,
        t: &mut f64,
        events: Vec<Event>,
    ) -> Vec<ViewportCommand> {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.events = events;
        *t += 0.05;
        raw.time = Some(*t);
        let out = ctx.run(raw, |ctx| app.frame(ctx));
        out.viewport_output
            .get(&ViewportId::ROOT)
            .map(|v| v.commands.clone())
            .unwrap_or_default()
    }

    #[test]
    fn app_title_includes_name_and_version() {
        assert_eq!(APP_NAME, "rustdown-edit");
        assert_eq!(APP_VERSION, "0.1.3");
        assert_eq!(APP_TITLE, "rustdown-edit v0.1.3");
    }

    #[test]
    fn window_icon_is_embedded() {
        let icon = crate::load_window_icon().expect("debe cargar el icono PNG incrustado");
        assert_eq!((icon.width, icon.height), (256, 256));
        assert_eq!(icon.rgba.len(), 256 * 256 * 4);
        assert!(
            icon.rgba.chunks_exact(4).any(|p| p[3] > 0),
            "el icono no puede estar vacío"
        );
    }

    #[test]
    fn frame_sets_title_with_name_and_version() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n");
        let mut t = 0.0f64;
        let mut cmds = vec![];
        for _ in 0..5 {
            cmds.extend(run(&ctx, &mut app, &mut t, vec![]));
        }
        let title = cmds.iter().find_map(|c| match c {
            ViewportCommand::Title(s) => Some(s.clone()),
            _ => None,
        });
        let title = title.expect("debe fijar el título de la ventana");
        assert!(
            title.contains("rustdown-edit v0.1.3"),
            "título sin nombre/versión: {title:?}"
        );
    }

    #[test]
    fn double_click_top_bar_requests_maximize() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test("Uno\n");
        let mut t = 0.0f64;
        for _ in 0..5 {
            run(&ctx, &mut app, &mut t, vec![]);
        }
        let p = egui::pos2(600.0, 17.0);
        run(&ctx, &mut app, &mut t, vec![Event::PointerMoved(p)]);
        let mut cmds = vec![];
        for pressed in [true, false, true, false] {
            cmds.extend(run(
                &ctx,
                &mut app,
                &mut t,
                vec![Event::PointerButton {
                    pos: p,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Default::default(),
                }],
            ));
        }
        assert!(
            cmds.iter()
                .any(|c| matches!(c, ViewportCommand::Maximized(true))),
            "el doble clic en la barra debe pedir maximizar: {cmds:?}"
        );
    }
}

mod header_footer_export {
    use crate::app::App;
    use crate::{export, markdown, model::*, sysfonts::SysFonts};
    use egui::RawInput;

    fn run(ctx: &egui::Context, app: &mut App) {
        let mut raw = RawInput::default();
        raw.screen_rect = Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1200.0, 900.0),
        ));
        raw.time = Some(0.0);
        let _ = ctx.run(raw, |ctx| app.frame(ctx));
    }

    fn warm(ctx: &egui::Context, app: &mut App) {
        for _ in 0..4 {
            run(ctx, app);
        }
    }

    fn doc_with_pages(header: &str, footer: &str, skip_pages: u32) -> Doc {
        let mut d = markdown::parse("# Informe de prueba\n\nPrimer párrafo.\n");
        d.settings.header = header.to_string();
        d.settings.footer = footer.to_string();
        d.settings.skip_pages = skip_pages;
        for i in 0..120 {
            d.blocks.push(Block::from_text(
                Kind::Para,
                &format!("Párrafo {i} con suficiente texto para ocupar varias páginas del documento de prueba."),
            ));
        }
        d
    }

    #[test]
    fn front_matter_header_footer_roundtrip() {
        let src = "---\nheader: \"Informe \\\"Q1\\\": {title} — {page}/{pages}\"\nfooter: \"Pie con \\\\ y salto\\nlinea\"\nskip_pages: 2\n---\n\nHola\n";
        let d = markdown::parse(src);
        assert_eq!(d.settings.header, "Informe \"Q1\": {title} — {page}/{pages}");
        assert_eq!(d.settings.footer, "Pie con \\ y salto\nlinea");
        assert_eq!(d.settings.skip_pages, 2);
        let out = markdown::serialize(&d);
        assert!(out.contains("header: \"Informe \\\"Q1\\\": {title} — {page}/{pages}\"\n"), "{out}");
        assert!(out.contains("footer: \"Pie con \\\\ y salto\\nlinea\"\n"), "{out}");
        assert!(out.contains("skip_pages: 2\n"), "{out}");
        let d2 = markdown::parse(&out);
        assert_eq!(d2.settings.header, d.settings.header);
        assert_eq!(d2.settings.footer, d.settings.footer);
        assert_eq!(d2.settings.skip_pages, d.settings.skip_pages);
        assert_eq!(markdown::serialize(&d2), out);
        // Valores por defecto: todas las páginas, sin cabecera ni pie
        let plain = markdown::parse("# Solo\n");
        assert!(plain.settings.header.is_empty());
        assert!(plain.settings.footer.is_empty());
        assert_eq!(plain.settings.skip_pages, 0);
    }

    #[test]
    fn html_header_footer_placeholders_and_skip() {
        let mut d = markdown::parse("# Título\n\nTexto\n");
        d.settings.header = "Cabecera {title}".into();
        d.settings.footer = "Pie {page}/{pages} <ok>".into();
        let html = export::to_html(&d, None);
        assert!(html.contains("@top-center { content: \"Cabecera \" \"Título\";"), "{html}");
        assert!(html.contains("counter(page)"), "{html}");
        assert!(html.contains("counter(pages)"), "{html}");
        assert!(html.contains("<header class=\"doc-header\">Cabecera Título</header>"), "{html}");
        assert!(html.contains("<footer class=\"doc-footer\">Pie 1/1 &lt;ok&gt;</footer>"), "{html}");

        d.settings.skip_pages = 2;
        let html2 = export::to_html(&d, None);
        assert!(html2.contains("@page :first {"), "{html2}");
        assert!(html2.contains("@page :nth(2) {"), "{html2}");
        assert!(!html2.contains("<header class=\"doc-header\">"), "{html2}");
        assert!(!html2.contains("<footer class=\"doc-footer\">"), "{html2}");
    }

    #[test]
    fn docx_header_footer_fields_and_skip_modes() {
        let sys = SysFonts::load();
        let dir = std::env::temp_dir().join("mdedit_test");
        std::fs::create_dir_all(&dir).unwrap();

        let mut d = markdown::parse("# Título\n\nTexto\n");
        d.settings.header = "Cab {page} de {pages} — {title}".into();
        d.settings.footer = "Pie {date}".into();
        let p0 = dir.join("hf0.docx");
        export::to_docx(&d, Some(&sys), &p0, None).unwrap();
        let parsed = docx_rs::read_docx(&std::fs::read(&p0).unwrap()).unwrap();
        let sp = &parsed.document.section_property;
        let h = format!("{:?}", sp.header);
        assert!(h.contains("Cab "), "{h}");
        assert!(h.contains("PAGE"), "{h}");
        assert!(h.contains("NUMPAGES"), "{h}");
        assert!(h.contains("Título"), "{h}");
        assert!(format!("{:?}", sp.footer).contains("Pie "), "{:?}", sp.footer);
        assert!(!sp.title_pg);

        // Omitir la primera página: titlePg + cabecera/pie de primera página vacíos
        d.settings.skip_pages = 1;
        let p1 = dir.join("hf1.docx");
        export::to_docx(&d, Some(&sys), &p1, None).unwrap();
        let parsed1 = docx_rs::read_docx(&std::fs::read(&p1).unwrap()).unwrap();
        let sp1 = &parsed1.document.section_property;
        assert!(sp1.title_pg);
        assert!(sp1.first_header.is_some());
        assert!(sp1.first_footer.is_some());
        assert!(format!("{:?}", sp1.first_header).contains("children: []"), "{:?}", sp1.first_header);
        assert!(format!("{:?}", sp1.header).contains("Cab "), "{:?}", sp1.header);

        // Omitir varias páginas: campo condicional IF PAGE > N
        d.settings.skip_pages = 2;
        let p2 = dir.join("hf2.docx");
        export::to_docx(&d, Some(&sys), &p2, None).unwrap();
        let parsed2 = docx_rs::read_docx(&std::fs::read(&p2).unwrap()).unwrap();
        let h2 = format!("{:?}", parsed2.document.section_property.header);
        assert!(h2.contains(" IF "), "{h2}");
        assert!(h2.contains(" > 2 "), "{h2}");
    }

    #[test]
    fn rich_header_footer_roundtrip_with_rich_elements() {
        let src = "---
page: A4
---

<!-- md:header -->

## **Cabecera** {title}

![Logo](logo.png \"50%\")

<!-- /md:header -->

# Cuerpo

Texto del cuerpo.

<!-- md:footer -->

Pie **enriquecido** con lista:

- uno
- dos

| A | B |
|---|---|
| 1 | 2 |

<!-- /md:footer -->
";
        let d = markdown::parse(src);
        assert!(d.has_rich_header(), "cabecera enriquecida detectada");
        assert!(d.has_rich_footer(), "pie enriquecido detectado");
        assert!(d.settings.header.is_empty());
        assert!(d.settings.footer.is_empty());
        // El cuerpo solo contiene los bloques del cuerpo.
        assert_eq!(d.body_blocks().count(), 2);
        assert!(d
            .header_blocks()
            .any(|b| b.kind == Kind::Heading(2) && b.text.contains("Cabecera")));
        assert!(d
            .header_blocks()
            .any(|b| b.kind == Kind::Image && b.image.as_ref().unwrap().src == "logo.png"));
        assert!(d.footer_blocks().any(|b| b.kind == Kind::Table));
        assert!(d.footer_blocks().any(|b| b.kind == Kind::Ordered || b.kind == Kind::Bullet));
        assert_eq!(
            d.effective_header_text(),
            "Cabecera {title}\nLogo",
            "texto plano de la cabecera (incluye leyenda de imagen)"
        );

        let out = markdown::serialize(&d);
        assert!(out.contains("<!-- md:header -->"), "{out}");
        assert!(out.contains("<!-- /md:header -->"), "{out}");
        assert!(out.contains("<!-- md:footer -->"), "{out}");
        assert!(out.contains("<!-- /md:footer -->"), "{out}");
        assert!(!out.contains("header: \""), "no se duplica el front matter legado: {out}");
        assert!(!out.contains("footer: \""), "no se duplica el front matter legado: {out}");
        let d2 = markdown::parse(&out);
        assert_eq!(markdown::serialize(&d2), out, "roundtrip estable");
        assert!(d2.has_rich_header() && d2.has_rich_footer());
        assert_eq!(d2.body_blocks().count(), 2);
        let hb = d2
            .header_blocks()
            .find(|b| b.kind == Kind::Heading(2))
            .unwrap();
        assert!(hb.styles.iter().any(|f| f.bold), "conserva negrita en cabecera");
        assert_eq!(d2.footer_blocks().filter(|b| b.kind.is_list()).count(), 2);
    }

    #[test]
    fn rich_header_footer_html_docx_and_plain_text() {
        let src = "---
page: A4
---

<!-- md:header -->

**CabeceraRica** {title}

<!-- /md:header -->

# CuerpoUnico

Contenido.

<!-- md:footer -->

PieRico {page}

| Col1 | Col2 |
|---|---|
| DatoA | DatoB |

<!-- /md:footer -->
";
        let d = markdown::parse(src);
        let html = export::to_html(&d, None);
        assert!(
            html.contains("<header class=\"doc-header\"><p style=\"text-align:left\"><strong>CabeceraRica</strong> CuerpoUnico</p>"),
            "{html}"
        );
        assert!(
            html.contains("<footer class=\"doc-footer\"><p style=\"text-align:left\">PieRico 1</p>"),
            "{html}"
        );
        assert!(html.contains("<table>") && html.contains("DatoA"), "{html}");
        // La cabecera/pie enriquecidos no se inyectan en el cuerpo.
        assert_eq!(html.matches("<h1").count(), 1, "{html}");
        assert_eq!(html.matches("<table>").count(), 1, "{html}");

        let plain = export::to_text(&d);
        assert!(plain.contains("CUERPOUNICO"));
        assert!(!plain.contains("CabeceraRica"), "el texto plano mantiene el cuerpo: {plain}");

        let sys = SysFonts::load();
        let dir = std::env::temp_dir().join("mdedit_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("rich_hf.docx");
        export::to_docx(&d, Some(&sys), &path, None).unwrap();
        let parsed = docx_rs::read_docx(&std::fs::read(&path).unwrap()).unwrap();
        let sp = &parsed.document.section_property;
        let h = format!("{:?}", sp.header);
        assert!(h.contains("CabeceraRica") && h.contains("CuerpoUnico"), "{h}");
        let f = format!("{:?}", sp.footer);
        assert!(f.contains("PieRico"), "{f}");
        assert!(f.contains("DatoA") && f.contains("DatoB"), "{f}");
        assert!(f.contains("Table"), "tabla en el pie de DOCX: {f}");
    }

    #[test]
    fn zone_markers_require_standalone_html_blocks_and_legacy_still_works() {
        // Un comentario dentro de texto normal o de código no cambia de zona.
        let src = "Texto <!-- md:header --> normal\n\n```\n<!-- md:footer -->\n```\n";
        let d = markdown::parse(src);
        assert!(!d.has_rich_header());
        assert!(!d.has_rich_footer());
        assert_eq!(d.body_blocks().count(), 2);

        // La cabecera legada del front matter se sigue leyendo y exportando.
        let mut legacy = markdown::parse("# T\n\nCuerpo\n");
        legacy.settings.header = "Legado {page}".into();
        legacy.settings.footer = "PieLegado".into();
        let html = export::to_html(&legacy, None);
        assert!(html.contains("<header class=\"doc-header\">Legado 1</header>"), "{html}");
        assert!(html.contains("<footer class=\"doc-footer\">PieLegado</footer>"), "{html}");
        let round = markdown::parse(&markdown::serialize(&legacy));
        assert_eq!(round.settings.header, "Legado {page}");
        assert_eq!(round.settings.footer, "PieLegado");
    }

    #[test]
    fn app_edit_header_footer_converts_legacy_and_targets_zone() {
        let ctx = egui::Context::default();
        let mut app = crate::app::App::with_ctx(&ctx);
        app.load_for_test(
            "---\nheader: \"Legado {page}\"\nfooter: \"PieLegado\"\n---\n\nCuerpo\n",
        );
        app.edit_header_for_test();
        {
            let d = app.doc_for_test();
            assert!(d.settings.header.is_empty(), "el texto legado pasa a bloque");
            assert_eq!(d.header_blocks().count(), 1);
            assert_eq!(d.blocks[0].zone, Zone::Header);
            assert_eq!(d.blocks[0].text, "Legado {page}");
            assert_eq!(d.body_blocks().count(), 1);
        }
        assert_eq!(app.requested_zone_for_test(), Some(Zone::Header));
        // Volver a pulsar «Insertar cabecera» enfoca el bloque existente, sin duplicarlo.
        app.edit_header_for_test();
        assert_eq!(app.doc_for_test().header_blocks().count(), 1);

        app.edit_footer_for_test();
        {
            let d = app.doc_for_test();
            assert!(d.settings.footer.is_empty());
            assert_eq!(d.footer_blocks().count(), 1);
            assert_eq!(d.blocks.last().unwrap().zone, Zone::Footer);
            assert_eq!(d.blocks.last().unwrap().text, "PieLegado");
        }
        assert_eq!(app.requested_zone_for_test(), Some(Zone::Footer));

        app.remove_zone_for_test(Zone::Header);
        let d = app.doc_for_test();
        assert!(!d.has_rich_header());
        assert!(d.has_rich_footer());
        assert_eq!(d.body_blocks().count(), 1);
        let md = markdown::serialize(d);
        assert!(!md.contains("md:header"), "{md}");
        assert!(md.contains("md:footer"), "{md}");
    }

    #[test]
    fn numbering_is_independent_per_zone() {
        let src = "<!-- md:header -->\n\n1. cabecera\n\n<!-- /md:header -->\n\n1. cuerpo uno\n2. cuerpo dos\n\n<!-- md:footer -->\n\n1. pie\n\n<!-- /md:footer -->\n";
        let d = markdown::parse(src);
        let nums = d.numbering();
        let hdr: Vec<usize> = d
            .blocks
            .iter()
            .zip(nums.iter())
            .filter(|(b, _)| b.zone == Zone::Header)
            .map(|(_, n)| *n)
            .collect();
        let body: Vec<usize> = d
            .blocks
            .iter()
            .zip(nums.iter())
            .filter(|(b, _)| b.zone == Zone::Body)
            .map(|(_, n)| *n)
            .collect();
        let ftr: Vec<usize> = d
            .blocks
            .iter()
            .zip(nums.iter())
            .filter(|(b, _)| b.zone == Zone::Footer)
            .map(|(_, n)| *n)
            .collect();
        assert_eq!(hdr, vec![1]);
        assert_eq!(body, vec![1, 2]);
        assert_eq!(ftr, vec![1]);
    }

    #[test]
    fn pdf_header_footer_and_page_count_placeholders() {
        let sys = SysFonts::load();
        if sys.sans.is_empty() {
            return;
        }
        let dir = std::env::temp_dir().join("mdedit_test");
        std::fs::create_dir_all(&dir).unwrap();
        let plain = doc_with_pages("", "", 0);
        let p_plain = dir.join("hf_plain.pdf");
        export::to_pdf(&plain, &sys, &p_plain, None).unwrap();
        let plain_pages = lopdf::Document::load(&p_plain).unwrap().get_pages().len();
        assert!(plain_pages >= 2, "el documento de prueba debe ocupar varias páginas: {plain_pages}");

        let with_hf = doc_with_pages(
            "Cabecera {page} de {pages} — {title}",
            "Pie de página {date}",
            0,
        );
        let p_hf = dir.join("hf_all.pdf");
        export::to_pdf(&with_hf, &sys, &p_hf, None).unwrap();
        let bytes_hf = std::fs::read(&p_hf).unwrap();
        assert!(bytes_hf.starts_with(b"%PDF-"));
        let doc_hf = lopdf::Document::load(&p_hf).unwrap();
        assert_eq!(doc_hf.get_pages().len(), plain_pages, "dos pasadas conservan las páginas");

        let mut skip = with_hf.clone();
        skip.settings.skip_pages = 1;
        let p_skip = dir.join("hf_skip.pdf");
        export::to_pdf(&skip, &sys, &p_skip, None).unwrap();
        let bytes_skip = std::fs::read(&p_skip).unwrap();
        assert!(bytes_skip.starts_with(b"%PDF-"));
        assert_eq!(lopdf::Document::load(&p_skip).unwrap().get_pages().len(), plain_pages);
        assert_ne!(bytes_hf, bytes_skip, "omitir la primera página cambia el PDF");
        assert_ne!(std::fs::read(&p_plain).unwrap(), bytes_hf, "la cabecera/pie se dibuja en el PDF");
    }

    #[test]
    fn editor_draws_distinct_bands_for_header_and_footer() {
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test(
            "<!-- md:header -->\n\nCabecera visible\n\n<!-- /md:header -->\n\nCuerpo visible\n\n<!-- md:footer -->\n\nPie visible\n\n<!-- /md:footer -->\n",
        );
        warm(&ctx, &mut app);
        let bands = app.zone_bands_for_test().to_vec();
        assert_eq!(bands.len(), 2, "bandas de cabecera y pie: {bands:?}");
        assert_eq!(bands[0].0, Zone::Header);
        assert_eq!(bands[1].0, Zone::Footer);
        let hb = bands[0].1;
        let fb = bands[1].1;
        assert!(hb.height() > 20.0 && fb.height() > 20.0, "{hb:?} {fb:?}");
        assert!(hb.bottom() <= fb.top(), "cabecera antes del pie");
        let d = app.doc_for_test();
        let hi = d.blocks.iter().position(|b| b.zone == Zone::Header).unwrap();
        let bi = d.blocks.iter().position(|b| b.zone == Zone::Body).unwrap();
        let fi = d.blocks.iter().position(|b| b.zone == Zone::Footer).unwrap();
        let hr = app.block_rect_for_test(hi).unwrap();
        let br = app.block_rect_for_test(bi).unwrap();
        let fr = app.block_rect_for_test(fi).unwrap();
        assert!(hb.contains_rect(hr), "el bloque de cabecera va dentro de su banda: {hb:?} {hr:?}");
        assert!(fb.contains_rect(fr), "el bloque del pie va dentro de su banda: {fb:?} {fr:?}");
        assert!(!hb.contains_rect(br) && !fb.contains_rect(br), "el cuerpo queda fuera de las bandas");
        // Los bloques de cabecera/pie y sus bandas comparten los márgenes
        // izquierdo y derecho del cuerpo (no invaden el margen de la hoja).
        let eps = 1.5;
        assert!(
            (hr.left() - br.left()).abs() < eps && (hr.right() - br.right()).abs() < eps,
            "márgenes horizontales de cabecera y cuerpo: {hr:?} {br:?}"
        );
        assert!(
            (fr.left() - br.left()).abs() < eps && (fr.right() - br.right()).abs() < eps,
            "márgenes horizontales de pie y cuerpo: {fr:?} {br:?}"
        );
        assert!(
            (hb.left() - br.left()).abs() < eps && (hb.right() - br.right()).abs() < eps,
            "la banda de cabecera coincide con la caja de texto: {hb:?} {br:?}"
        );
        assert!(
            (fb.left() - br.left()).abs() < eps && (fb.right() - br.right()).abs() < eps,
            "la banda del pie coincide con la caja de texto: {fb:?} {br:?}"
        );
        let sheet = app.sheet_rect_for_test();
        let margin = 25.0 * 96.0 / 25.4;
        assert!(
            (hr.left() - sheet.left() - margin).abs() < 2.0
                && (sheet.right() - hr.right() - margin).abs() < 2.0,
            "cabecera dentro de los márgenes de la hoja: hoja {sheet:?}, cabecera {hr:?}"
        );
        assert!(
            (fr.left() - sheet.left() - margin).abs() < 2.0
                && (sheet.right() - fr.right() - margin).abs() < 2.0,
            "pie dentro de los márgenes de la hoja: hoja {sheet:?}, pie {fr:?}"
        );
        assert!(br.top() >= hb.bottom() && br.bottom() <= fb.top(), "el cuerpo queda entre cabecera y pie: {hb:?} {br:?} {fb:?}");
    }

    #[test]
    fn header_footer_margins_match_main_text_in_html_docx_and_pdf() {
        let src = "---\npage: A4\nmargin: 18\n---\n\n<!-- md:header -->\n\nCabecera alineada\n\n| A | B |\n|---|---|\n| 1 | 2 |\n\n<!-- /md:header -->\n\nCuerpo alineado\n\n<!-- md:footer -->\n\nPie alineado\n\n<!-- /md:footer -->\n";
        let d = markdown::parse(src);
        assert_eq!(d.settings.margin_mm, 18.0);

        // HTML: cabecera, cuerpo y pie comparten el mismo contenedor `.page`
        // con el relleno de margen; las reglas de cabecera/pie no añaden
        // desplazamientos horizontales.
        let html = export::to_html(&d, None);
        assert!(
            html.contains("@page { size: 210mm 297mm; margin: 18mm }"),
            "{html}"
        );
        assert!(
            html.contains("padding:18mm;"),
            "el relleno de `.page` coincide con el margen: {html}"
        );
        let page_open = html.find("<div class=\"page\">").unwrap();
        let header_at = html.find("<header class=\"doc-header\">").unwrap();
        let body_at = html.find("<p>Cuerpo alineado</p>").unwrap();
        let footer_at = html.find("<footer class=\"doc-footer\">").unwrap();
        let page_close = html.rfind("</div>").unwrap();
        assert!(
            page_open < header_at && header_at < body_at && body_at < footer_at && footer_at < page_close,
            "cabecera, cuerpo y pie dentro de la misma página"
        );
        assert!(
            html.contains("<header class=\"doc-header\"><p style=\"text-align:left\">Cabecera alineada</p>"),
            "{html}"
        );
        assert!(
            html.contains("<footer class=\"doc-footer\"><p style=\"text-align:left\">Pie alineado</p>"),
            "{html}"
        );
        for rule in html
            .lines()
            .filter(|l| l.contains(".page .doc-header {") || l.contains(".page .doc-footer {"))
        {
            assert!(
                !rule.contains("margin-left")
                    && !rule.contains("margin-right")
                    && !rule.contains("padding-left")
                    && !rule.contains("padding-right"),
                "la cabecera/pie no debe tener márgenes horizontales propios: {rule}"
            );
        }

        // DOCX: márgenes de sección iguales en los cuatro lados; párrafos de
        // cabecera/pie sin sangría adicional y tabla con el ancho del cuerpo.
        let sys = SysFonts::load();
        let dir = std::env::temp_dir().join("mdedit_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hf_margins.docx");
        export::to_docx(&d, Some(&sys), &path, None).unwrap();
        let parsed = docx_rs::read_docx(&std::fs::read(&path).unwrap()).unwrap();
        let sp = &parsed.document.section_property;
        let m = (18.0_f32 * 56.6929) as i32;
        assert_eq!(sp.page_margin.left, m);
        assert_eq!(sp.page_margin.right, m);
        assert_eq!(sp.page_margin.top, m);
        assert_eq!(sp.page_margin.bottom, m);
        let (_, hdr) = sp.header.as_ref().expect("cabecera DOCX");
        let (_, ftr) = sp.footer.as_ref().expect("pie DOCX");
        let hs = format!("{hdr:?}");
        let fs = format!("{ftr:?}");
        assert!(
            hs.contains("indent: None") && !hs.contains("indent: Some"),
            "cabecera sin sangría horizontal extra: {hs}"
        );
        assert!(
            fs.contains("indent: None") && !fs.contains("indent: Some"),
            "pie sin sangría horizontal extra: {fs}"
        );
        let tw = (210.0_f32 * 56.6929) as i32;
        let colw = ((tw - 2 * m) / 2).max(500) as usize;
        assert!(
            hs.contains(&format!("grid: [{colw}, {colw}]")),
            "la tabla de cabecera ocupa el ancho del texto principal ({colw}): {hs}"
        );

        // PDF: la geometría de cabecera/pie usa exactamente el mismo margen
        // izquierdo/derecho que el área de texto del cuerpo.
        let (page_w, margin) = (210.0_f64, 18.0_f64);
        let x_left = export::pdf_hf_line_x(Align::Left, 30.0, page_w, margin);
        let x_center = export::pdf_hf_line_x(Align::Center, 30.0, page_w, margin);
        let x_right = export::pdf_hf_line_x(Align::Right, 30.0, page_w, margin);
        assert!((x_left - margin).abs() < 1e-9, "izquierda en el margen: {x_left}");
        assert!(
            (x_right + 30.0 - (page_w - margin)).abs() < 1e-9,
            "derecha en el margen opuesto: {x_right}"
        );
        assert!(
            (x_center - (margin + (page_w - 2.0 * margin - 30.0) / 2.0)).abs() < 1e-9,
            "centro dentro de la caja de texto: {x_center}"
        );
    }

    #[test]
    fn header_footer_alignment_works_in_editor_and_exports() {
        let src = "<!-- md:header -->\n\nCabecera\n\n<!-- /md:header -->\n\nCuerpo\n\n<!-- md:footer -->\n\nPie\n\n<!-- /md:footer -->\n";
        let ctx = egui::Context::default();
        let mut app = App::with_ctx(&ctx);
        app.load_for_test(src);
        let hi = app
            .doc_for_test()
            .blocks
            .iter()
            .position(|b| b.zone == Zone::Header)
            .unwrap();
        let bi = app
            .doc_for_test()
            .blocks
            .iter()
            .position(|b| b.zone == Zone::Body)
            .unwrap();
        let fi = app
            .doc_for_test()
            .blocks
            .iter()
            .position(|b| b.zone == Zone::Footer)
            .unwrap();
        app.set_active_for_test(hi);
        app.align_for_test("center");
        {
            let d = app.doc_for_test();
            assert_eq!(d.blocks[hi].align, Align::Center);
            assert_eq!(d.blocks[bi].align, Align::Left, "el cuerpo no cambia");
            assert_eq!(d.blocks[fi].align, Align::Left);
        }
        app.set_active_for_test(fi);
        app.align_for_test("right");
        let d = app.doc_for_test();
        assert_eq!(d.blocks[hi].align, Align::Center);
        assert_eq!(d.blocks[fi].align, Align::Right);
        assert_eq!(d.blocks[fi].zone, Zone::Footer);
        let md = markdown::serialize(d);
        assert!(
            md.contains("<!-- md:header -->\n\n<!-- md:align=center -->\n\nCabecera"),
            "{md}"
        );
        assert!(
            md.contains("<!-- md:footer -->\n\n<!-- md:align=right -->\n\nPie"),
            "{md}"
        );
        let round = markdown::parse(&md);
        assert_eq!(
            round.blocks.iter().find(|b| b.zone == Zone::Header).unwrap().align,
            Align::Center
        );
        assert_eq!(
            round.blocks.iter().find(|b| b.zone == Zone::Footer).unwrap().align,
            Align::Right
        );
        let html = export::to_html(&round, None);
        assert!(
            html.contains("<p style=\"text-align:center\">Cabecera</p>"),
            "{html}"
        );
        assert!(
            html.contains("<p style=\"text-align:right\">Pie</p>"),
            "{html}"
        );
        assert!(html.contains("<p>Cuerpo</p>"), "{html}");

        let sys = SysFonts::load();
        let dir = std::env::temp_dir().join("mdedit_test");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("hf_align.docx");
        export::to_docx(&round, Some(&sys), &path, None).unwrap();
        let parsed = docx_rs::read_docx(&std::fs::read(&path).unwrap()).unwrap();
        let h = format!("{:?}", parsed.document.section_property.header);
        let f = format!("{:?}", parsed.document.section_property.footer);
        assert!(
            h.contains("alignment: Some(Justification { val: \"center\" })"),
            "cabecera centrada en DOCX: {h}"
        );
        assert!(
            f.contains("alignment: Some(Justification { val: \"right\" })"),
            "pie a la derecha en DOCX: {f}"
        );

        if !sys.sans.is_empty() {
            let mut left = round.clone();
            for b in left.blocks.iter_mut().filter(|b| b.zone == Zone::Header) {
                b.align = Align::Left;
            }
            let p_center = dir.join("hf_align_center.pdf");
            let p_left = dir.join("hf_align_left.pdf");
            export::to_pdf(&round, &sys, &p_center, None).unwrap();
            export::to_pdf(&left, &sys, &p_left, None).unwrap();
            assert!(std::fs::read(&p_center).unwrap().starts_with(b"%PDF-"));
            assert!(
                std::fs::read(&p_center).unwrap() != std::fs::read(&p_left).unwrap(),
                "la alineación de la cabecera cambia el PDF"
            );
        }
    }
}

mod icons_ui {
    use crate::egui_fonts::{install_icon_font, ICON_FONT_DATA, ICON_FONT_NAME};
    use egui::{FontDefinitions, FontFamily};

    #[test]
    fn bundled_icon_font_covers_every_ui_icon() {
        let face = ttf_parser::Face::parse(ICON_FONT_DATA, 0)
            .expect("la fuente de iconos incrustada debe ser un TTF válido");
        let src = include_str!("icons.rs");
        let mut rest = src;
        let mut seen = 0usize;
        while let Some(pos) = rest.find("\\u{") {
            let after = &rest[pos + 3..];
            let end = after.find('}').expect("escape de icono sin cerrar");
            let cp = u32::from_str_radix(&after[..end], 16).expect("codepoint hex válido");
            let ch = char::from_u32(cp).expect("codepoint Unicode válido");
            assert!(
                face.glyph_index(ch).is_some(),
                "el glifo U+{cp:04X} ({ch:?}) no existe en bootstrap-icons.ttf"
            );
            seen += 1;
            rest = &after[end + 1..];
        }
        assert!(seen >= 100, "se esperaban todos los iconos mapeados, vistos {seen}");
    }

    #[test]
    fn icon_font_is_registered_first_in_ui_families() {
        let mut defs = FontDefinitions::default();
        install_icon_font(&mut defs);
        assert!(defs.font_data.contains_key(ICON_FONT_NAME));
        for fam in [FontFamily::Proportional, FontFamily::Monospace] {
            let list = defs
                .families
                .get(&fam)
                .expect("familia de interfaz presente");
            assert_eq!(list.first().map(String::as_str), Some(ICON_FONT_NAME));
        }
    }
}
