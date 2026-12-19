//! Resaltado de sintaxis ligero para bloques de código (sin dependencias externas).
//! Un único analizador léxico configurable por lenguaje; la salida concatenada
//! es siempre idéntica al texto original.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tok {
    Plain,
    Keyword,
    Type,
    Str,
    Number,
    Comment,
    Function,
    Macro,
    Literal,
}

/// Paleta (tema claro, tipo GitHub).
pub fn tok_color(t: Tok) -> Option<[u8; 3]> {
    match t {
        Tok::Plain => None,
        Tok::Keyword => Some([0xcf, 0x22, 0x2e]),
        Tok::Type => Some([0x95, 0x38, 0x00]),
        Tok::Str => Some([0x0a, 0x30, 0x69]),
        Tok::Number => Some([0x05, 0x50, 0xae]),
        Tok::Comment => Some([0x6e, 0x77, 0x81]),
        Tok::Function => Some([0x82, 0x50, 0xdf]),
        Tok::Macro => Some([0x11, 0x63, 0x29]),
        Tok::Literal => Some([0x05, 0x50, 0xae]),
    }
}

pub struct Spec {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    line: &'static [&'static str],
    block: Option<(&'static str, &'static str)>,
    strings: &'static [char],
    kw: &'static [&'static str],
    types: &'static [&'static str],
    lits: &'static [&'static str],
    ci: bool,
    /// Heurística: identificadores con mayúscula inicial se tratan como tipos.
    caps_types: bool,
    kind: Kind,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Code,
    Markup,
    Json,
}

const C_KW: &[&str] = &[
    "if", "else", "for", "while", "do", "switch", "case", "default", "break", "continue", "return",
    "goto", "struct", "union", "enum", "typedef", "static", "extern", "const", "volatile",
    "register", "inline", "sizeof", "auto", "restrict",
];
const C_TY: &[&str] = &[
    "int", "long", "short", "char", "float", "double", "void", "unsigned", "signed", "size_t",
    "bool", "uint8_t", "uint16_t", "uint32_t", "uint64_t", "int8_t", "int16_t", "int32_t",
    "int64_t",
];

pub static LANGS: &[Spec] = &[
    Spec {
        name: "rust",
        aliases: &["rs"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum",
            "extern", "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move",
            "mut", "pub", "ref", "return", "self", "Self", "static", "struct", "super", "trait",
            "type", "unsafe", "use", "where", "while",
        ],
        types: &[
            "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
            "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result", "Box",
        ],
        lits: &["true", "false", "None", "Some", "Ok", "Err"],
    },
    Spec {
        name: "python",
        aliases: &["py", "python3"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
            "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in",
            "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while",
            "with", "yield", "match", "case",
        ],
        types: &[
            "int", "str", "float", "bool", "list", "dict", "set", "tuple", "bytes", "object",
        ],
        lits: &["True", "False", "None", "self", "cls"],
    },
    Spec {
        name: "javascript",
        aliases: &["js", "jsx", "node", "mjs", "cjs"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\'', '`'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "async",
            "await",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "debugger",
            "default",
            "delete",
            "do",
            "else",
            "export",
            "extends",
            "finally",
            "for",
            "function",
            "if",
            "import",
            "in",
            "instanceof",
            "let",
            "new",
            "of",
            "return",
            "static",
            "super",
            "switch",
            "this",
            "throw",
            "try",
            "typeof",
            "var",
            "void",
            "while",
            "with",
            "yield",
            "from",
            "as",
        ],
        types: &[],
        lits: &["true", "false", "null", "undefined", "NaN", "Infinity"],
    },
    Spec {
        name: "typescript",
        aliases: &["ts", "tsx"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\'', '`'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract",
            "as",
            "async",
            "await",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "declare",
            "default",
            "delete",
            "do",
            "else",
            "enum",
            "export",
            "extends",
            "finally",
            "for",
            "from",
            "function",
            "if",
            "implements",
            "import",
            "in",
            "instanceof",
            "interface",
            "keyof",
            "let",
            "namespace",
            "new",
            "of",
            "private",
            "protected",
            "public",
            "readonly",
            "return",
            "static",
            "super",
            "switch",
            "this",
            "throw",
            "try",
            "type",
            "typeof",
            "var",
            "void",
            "while",
            "yield",
        ],
        types: &[
            "string", "number", "boolean", "any", "unknown", "never", "object", "symbol", "bigint",
        ],
        lits: &["true", "false", "null", "undefined"],
    },
    Spec {
        name: "java",
        aliases: &[],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract",
            "assert",
            "break",
            "case",
            "catch",
            "class",
            "continue",
            "default",
            "do",
            "else",
            "enum",
            "extends",
            "final",
            "finally",
            "for",
            "if",
            "implements",
            "import",
            "instanceof",
            "interface",
            "native",
            "new",
            "package",
            "private",
            "protected",
            "public",
            "return",
            "static",
            "super",
            "switch",
            "synchronized",
            "this",
            "throw",
            "throws",
            "try",
            "var",
            "volatile",
            "while",
        ],
        types: &[
            "int", "long", "short", "byte", "char", "float", "double", "boolean", "void", "String",
        ],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "c",
        aliases: &["h"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: C_KW,
        types: C_TY,
        lits: &["NULL", "true", "false"],
    },
    Spec {
        name: "cpp",
        aliases: &["c++", "cc", "cxx", "hpp", "hh"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "alignas",
            "auto",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "constexpr",
            "continue",
            "default",
            "delete",
            "do",
            "else",
            "enum",
            "explicit",
            "export",
            "extern",
            "final",
            "for",
            "friend",
            "goto",
            "if",
            "inline",
            "namespace",
            "new",
            "noexcept",
            "operator",
            "override",
            "private",
            "protected",
            "public",
            "return",
            "sizeof",
            "static",
            "struct",
            "switch",
            "template",
            "this",
            "throw",
            "try",
            "typedef",
            "typename",
            "union",
            "using",
            "virtual",
            "volatile",
            "while",
        ],
        types: &[
            "int", "long", "short", "char", "float", "double", "void", "unsigned", "signed",
            "bool", "size_t", "string", "vector", "map", "std",
        ],
        lits: &["nullptr", "NULL", "true", "false"],
    },
    Spec {
        name: "csharp",
        aliases: &["cs", "c#"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract",
            "as",
            "async",
            "await",
            "base",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "default",
            "do",
            "else",
            "enum",
            "event",
            "extends",
            "finally",
            "for",
            "foreach",
            "if",
            "in",
            "interface",
            "internal",
            "is",
            "lock",
            "namespace",
            "new",
            "operator",
            "out",
            "override",
            "params",
            "private",
            "protected",
            "public",
            "readonly",
            "ref",
            "return",
            "sealed",
            "static",
            "struct",
            "switch",
            "this",
            "throw",
            "try",
            "using",
            "var",
            "virtual",
            "void",
            "while",
            "yield",
        ],
        types: &[
            "int", "long", "short", "byte", "char", "float", "double", "decimal", "bool", "string",
            "object",
        ],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "go",
        aliases: &["golang"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\'', '`'],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "break",
            "case",
            "chan",
            "const",
            "continue",
            "default",
            "defer",
            "else",
            "fallthrough",
            "for",
            "func",
            "go",
            "goto",
            "if",
            "import",
            "interface",
            "map",
            "package",
            "range",
            "return",
            "select",
            "struct",
            "switch",
            "type",
            "var",
        ],
        types: &[
            "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32",
            "uint64", "float32", "float64", "string", "bool", "byte", "rune", "error",
        ],
        lits: &["true", "false", "nil", "iota"],
    },
    Spec {
        name: "php",
        aliases: &[],
        line: &["//", "#"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract",
            "and",
            "as",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "default",
            "do",
            "echo",
            "else",
            "elseif",
            "extends",
            "final",
            "finally",
            "for",
            "foreach",
            "function",
            "if",
            "implements",
            "include",
            "interface",
            "namespace",
            "new",
            "or",
            "private",
            "protected",
            "public",
            "require",
            "return",
            "static",
            "switch",
            "throw",
            "trait",
            "try",
            "use",
            "var",
            "while",
            "yield",
        ],
        types: &[
            "int", "string", "float", "bool", "array", "object", "mixed", "void",
        ],
        lits: &["true", "false", "null", "TRUE", "FALSE", "NULL"],
    },
    Spec {
        name: "ruby",
        aliases: &["rb"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "alias", "and", "begin", "break", "case", "class", "def", "defined?", "do", "else",
            "elsif", "end", "ensure", "for", "if", "in", "module", "next", "not", "or", "redo",
            "rescue", "retry", "return", "self", "super", "then", "undef", "unless", "until",
            "when", "while", "yield", "require", "puts",
        ],
        types: &[],
        lits: &["true", "false", "nil"],
    },
    Spec {
        name: "swift",
        aliases: &[],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "associatedtype",
            "break",
            "case",
            "catch",
            "class",
            "continue",
            "default",
            "defer",
            "deinit",
            "do",
            "else",
            "enum",
            "extension",
            "fallthrough",
            "fileprivate",
            "for",
            "func",
            "guard",
            "if",
            "import",
            "in",
            "init",
            "inout",
            "internal",
            "let",
            "open",
            "operator",
            "private",
            "protocol",
            "public",
            "return",
            "self",
            "static",
            "struct",
            "subscript",
            "super",
            "switch",
            "throw",
            "throws",
            "try",
            "typealias",
            "var",
            "where",
            "while",
        ],
        types: &[
            "Int",
            "Double",
            "Float",
            "Bool",
            "String",
            "Array",
            "Dictionary",
            "Optional",
        ],
        lits: &["true", "false", "nil"],
    },
    Spec {
        name: "kotlin",
        aliases: &["kt", "kts"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract",
            "as",
            "break",
            "by",
            "catch",
            "class",
            "companion",
            "const",
            "continue",
            "data",
            "do",
            "else",
            "enum",
            "finally",
            "for",
            "fun",
            "if",
            "import",
            "in",
            "init",
            "inline",
            "interface",
            "is",
            "lateinit",
            "object",
            "open",
            "override",
            "package",
            "private",
            "protected",
            "public",
            "return",
            "sealed",
            "super",
            "this",
            "throw",
            "try",
            "typealias",
            "val",
            "var",
            "when",
            "while",
        ],
        types: &[
            "Int", "Long", "Double", "Float", "Boolean", "String", "Unit", "Any",
        ],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "scala",
        aliases: &[],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract",
            "case",
            "catch",
            "class",
            "def",
            "do",
            "else",
            "extends",
            "final",
            "finally",
            "for",
            "forSome",
            "if",
            "implicit",
            "import",
            "lazy",
            "match",
            "new",
            "object",
            "override",
            "package",
            "private",
            "protected",
            "return",
            "sealed",
            "super",
            "this",
            "throw",
            "trait",
            "try",
            "type",
            "val",
            "var",
            "while",
            "with",
            "yield",
        ],
        types: &["Int", "Long", "Double", "Boolean", "String", "Unit", "Any"],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "dart",
        aliases: &[],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract",
            "as",
            "assert",
            "async",
            "await",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "default",
            "do",
            "else",
            "enum",
            "extends",
            "factory",
            "final",
            "finally",
            "for",
            "if",
            "implements",
            "import",
            "in",
            "is",
            "late",
            "library",
            "mixin",
            "new",
            "override",
            "return",
            "static",
            "super",
            "switch",
            "this",
            "throw",
            "try",
            "var",
            "void",
            "while",
            "with",
            "yield",
        ],
        types: &[
            "int", "double", "num", "bool", "String", "List", "Map", "Set",
        ],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "sql",
        aliases: &["mysql", "postgres", "postgresql", "sqlite", "plsql"],
        line: &["--"],
        block: Some(("/*", "*/")),
        strings: &['\'', '"'],
        kind: Kind::Code,
        ci: true,
        caps_types: false,
        kw: &[
            "select",
            "from",
            "where",
            "and",
            "or",
            "not",
            "insert",
            "into",
            "values",
            "update",
            "set",
            "delete",
            "create",
            "table",
            "drop",
            "alter",
            "add",
            "index",
            "primary",
            "key",
            "foreign",
            "references",
            "join",
            "inner",
            "left",
            "right",
            "outer",
            "full",
            "cross",
            "on",
            "group",
            "by",
            "order",
            "having",
            "limit",
            "offset",
            "union",
            "all",
            "distinct",
            "as",
            "in",
            "is",
            "like",
            "between",
            "exists",
            "case",
            "when",
            "then",
            "else",
            "end",
            "begin",
            "commit",
            "rollback",
            "view",
            "default",
            "constraint",
            "unique",
            "check",
            "with",
            "asc",
            "desc",
            "count",
            "sum",
            "avg",
            "min",
            "max",
        ],
        types: &[
            "int",
            "integer",
            "bigint",
            "smallint",
            "varchar",
            "char",
            "text",
            "date",
            "datetime",
            "timestamp",
            "boolean",
            "decimal",
            "numeric",
            "float",
            "double",
            "serial",
            "uuid",
            "json",
        ],
        lits: &["null", "true", "false"],
    },
    Spec {
        name: "bash",
        aliases: &["sh", "shell", "zsh", "console"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "if", "then", "else", "elif", "fi", "for", "in", "do", "done", "while", "until",
            "case", "esac", "function", "return", "exit", "export", "local", "readonly", "source",
            "alias", "unset", "select", "echo", "cd", "ls", "grep", "cat", "sudo", "mkdir", "rm",
            "cp", "mv", "chmod", "git", "cargo", "npm", "pip", "apt", "docker",
        ],
        types: &[],
        lits: &["true", "false"],
    },
    Spec {
        name: "powershell",
        aliases: &["ps1", "pwsh"],
        line: &["#"],
        block: Some(("<#", "#>")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: true,
        caps_types: false,
        kw: &[
            "if", "else", "elseif", "foreach", "for", "while", "do", "switch", "function",
            "return", "param", "begin", "process", "end", "try", "catch", "finally", "throw",
            "break", "continue", "in", "filter", "workflow",
        ],
        types: &[],
        lits: &["$true", "$false", "$null"],
    },
    Spec {
        name: "lua",
        aliases: &[],
        line: &["--"],
        block: Some(("--[[", "]]")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "and", "break", "do", "else", "elseif", "end", "for", "function", "goto", "if", "in",
            "local", "not", "or", "repeat", "return", "then", "until", "while",
        ],
        types: &[],
        lits: &["true", "false", "nil"],
    },
    Spec {
        name: "r",
        aliases: &["rlang"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "if", "else", "repeat", "while", "function", "for", "next", "break", "in", "library",
            "require", "return",
        ],
        types: &[],
        lits: &["TRUE", "FALSE", "NULL", "NA", "Inf", "NaN"],
    },
    Spec {
        name: "perl",
        aliases: &["pl"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "my", "our", "local", "sub", "if", "elsif", "else", "unless", "while", "until", "for",
            "foreach", "return", "last", "next", "use", "package", "require", "print", "die",
            "eval",
        ],
        types: &[],
        lits: &[],
    },
    Spec {
        name: "haskell",
        aliases: &["hs"],
        line: &["--"],
        block: Some(("{-", "-}")),
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "case", "class", "data", "deriving", "do", "else", "if", "import", "in", "instance",
            "let", "module", "newtype", "of", "then", "type", "where",
        ],
        types: &[
            "Int", "Integer", "Double", "Float", "Bool", "Char", "String", "Maybe", "Either", "IO",
        ],
        lits: &["True", "False", "Nothing"],
    },
    Spec {
        name: "css",
        aliases: &["scss", "less"],
        line: &[],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: true,
        caps_types: false,
        kw: &[
            "important",
            "media",
            "import",
            "keyframes",
            "font-face",
            "supports",
            "charset",
        ],
        types: &[],
        lits: &[
            "none", "auto", "inherit", "initial", "block", "flex", "grid", "relative", "absolute",
            "fixed",
        ],
    },
    Spec {
        name: "html",
        aliases: &["htm", "xhtml", "vue", "svelte"],
        line: &[],
        block: Some(("<!--", "-->")),
        strings: &['"', '\''],
        kind: Kind::Markup,
        ci: true,
        caps_types: false,
        kw: &[],
        types: &[],
        lits: &[],
    },
    Spec {
        name: "xml",
        aliases: &["svg", "xaml", "plist"],
        line: &[],
        block: Some(("<!--", "-->")),
        strings: &['"', '\''],
        kind: Kind::Markup,
        ci: false,
        caps_types: false,
        kw: &[],
        types: &[],
        lits: &[],
    },
    Spec {
        name: "json",
        aliases: &["jsonc", "json5"],
        line: &[],
        block: None,
        strings: &['"'],
        kind: Kind::Json,
        ci: false,
        caps_types: false,
        kw: &[],
        types: &[],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "yaml",
        aliases: &["yml"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[],
        types: &[],
        lits: &["true", "false", "null", "yes", "no", "on", "off"],
    },
    Spec {
        name: "toml",
        aliases: &["ini", "cfg"],
        line: &["#", ";"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[],
        types: &[],
        lits: &["true", "false"],
    },
    Spec {
        name: "zig",
        aliases: &["zon"],
        line: &["//"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "const", "var", "fn", "pub", "return", "if", "else", "while", "for", "switch", "break",
            "continue", "defer", "errdefer", "try", "catch", "unreachable", "comptime", "inline",
            "export", "extern", "packed", "align", "allowzero", "noalias", "struct", "enum",
            "union", "opaque", "error", "test", "asm", "usingnamespace", "orelse", "and", "or",
        ],
        types: &[
            "i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize",
            "f16", "f32", "f64", "f80", "f128", "bool", "void", "noreturn", "type", "anytype",
            "anyopaque",
        ],
        lits: &["true", "false", "null", "undefined"],
    },
    Spec {
        name: "nim",
        aliases: &["nimble"],
        line: &["#"],
        block: Some(("#[", "]#")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "proc", "func", "method", "iterator", "converter", "template", "macro", "type",
            "object", "ref", "ptr", "var", "let", "const", "if", "elif", "else", "when", "case",
            "of", "for", "in", "while", "break", "continue", "return", "yield", "discard", "try",
            "except", "finally", "raise", "defer", "block", "and", "or", "not", "xor", "div",
            "mod", "is", "isnot", "notin", "as", "import", "from", "export", "include", "mixin",
        ],
        types: &[
            "int", "int8", "int16", "int32", "int64", "uint", "uint8", "uint16", "uint32",
            "uint64", "float", "float32", "float64", "bool", "char", "string", "seq", "array",
            "tuple",
        ],
        lits: &["true", "false", "nil"],
    },
    Spec {
        name: "crystal",
        aliases: &["cr"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract", "alias", "as", "asm", "begin", "break", "case", "class", "def", "do",
            "else", "elsif", "end", "ensure", "enum", "extend", "for", "fun", "if", "in",
            "include", "instance_sizeof", "is_a?", "lib", "macro", "module", "next", "of", "out",
            "pointerof", "private", "protected", "require", "rescue", "return", "select", "self",
            "sizeof", "struct", "super", "then", "typeof", "uninitialized", "union", "unless",
            "until", "verbatim", "when", "while", "with", "yield",
        ],
        types: &[
            "Int8", "Int16", "Int32", "Int64", "UInt8", "UInt16", "UInt32", "UInt64", "Float32",
            "Float64", "Bool", "Char", "String", "Array", "Hash", "Symbol", "Nil", "Void",
        ],
        lits: &["true", "false", "nil"],
    },
    Spec {
        name: "elixir",
        aliases: &["ex", "exs"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "def", "defp", "defmodule", "defmacro", "defmacrop", "defstruct", "defguard", "do",
            "end", "if", "unless", "else", "case", "cond", "with", "fn", "when", "receive",
            "send", "after", "try", "rescue", "catch", "raise", "throw", "import", "alias",
            "require", "use", "for", "in", "and", "or", "not", "true", "false", "nil", "quote",
            "unquote", "super",
        ],
        types: &["integer", "float", "boolean", "atom", "string", "list", "map", "tuple"],
        lits: &["true", "false", "nil"],
    },
    Spec {
        name: "erlang",
        aliases: &["erl", "escript"],
        line: &["%"],
        block: None,
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "after", "begin", "case", "catch", "cond", "end", "fun", "if", "let", "of", "receive",
            "try", "when", "and", "or", "not", "band", "bor", "bxor", "bsl", "bsr", "div", "rem",
            "xor", "spec", "type", "record", "export",
        ],
        types: &["integer", "float", "atom", "list", "tuple", "map", "binary", "pid"],
        lits: &["true", "false", "undefined", "ok", "error"],
    },
    Spec {
        name: "ocaml",
        aliases: &["ml", "mli"],
        line: &[],
        block: Some(("(*", "*)")),
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "and", "as", "assert", "begin", "class", "constraint", "do", "done", "downto", "else",
            "end", "exception", "external", "for", "fun", "function", "functor", "if", "in",
            "include", "inherit", "initializer", "lazy", "let", "match", "method", "module",
            "mutable", "new", "nonrec", "object", "of", "open", "or", "private", "rec", "sig",
            "struct", "then", "to", "try", "type", "val", "virtual", "when", "while", "with",
        ],
        types: &[
            "int", "float", "bool", "char", "string", "unit", "list", "array", "option", "result",
            "bytes",
        ],
        lits: &["true", "false", "None", "Some", "Ok", "Error"],
    },
    Spec {
        name: "fsharp",
        aliases: &["fs", "fsx", "fsi"],
        line: &["//"],
        block: Some(("(*", "*)")),
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "abstract", "and", "as", "assert", "base", "begin", "class", "default", "delegate",
            "do", "done", "downcast", "downto", "elif", "else", "end", "exception", "extern",
            "finally", "fixed", "for", "fun", "function", "global", "if", "in", "inherit",
            "inline", "interface", "internal", "lazy", "let", "match", "member", "module",
            "mutable", "namespace", "new", "null", "of", "open", "or", "override", "private",
            "public", "rec", "return", "static", "struct", "then", "to", "try", "type", "upcast",
            "use", "val", "void", "when", "while", "with", "yield",
        ],
        types: &[
            "int", "int64", "float", "float32", "bool", "char", "string", "unit", "list", "array",
            "option", "result", "seq", "Map", "Set",
        ],
        lits: &["true", "false", "None", "Some", "Ok", "Error"],
    },
    Spec {
        name: "clojure",
        aliases: &["clj", "cljs", "cljc", "edn"],
        line: &[";"],
        block: None,
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "def", "defn", "defmacro", "defmulti", "defmethod", "defprotocol", "defrecord",
            "deftype", "defonce", "let", "fn", "if", "when", "cond", "case", "do", "loop", "recur",
            "try", "catch", "finally", "throw", "ns", "require", "import", "use", "quote", "var",
            "new", "set!", "doseq", "dotimes", "for", "and", "or", "not", "nil?",
        ],
        types: &["String", "Integer", "Long", "Double", "Boolean", "Keyword", "Symbol", "Map", "Set", "Vector"],
        lits: &["true", "false", "nil"],
    },
    Spec {
        name: "groovy",
        aliases: &["gradle", "gvy"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "as", "assert", "break", "case", "catch", "class", "const", "continue", "def",
            "default", "do", "else", "enum", "extends", "finally", "for", "if", "implements",
            "import", "in", "instanceof", "interface", "new", "package", "return", "static",
            "super", "switch", "this", "throw", "throws", "trait", "try", "while", "yield",
        ],
        types: &["int", "long", "float", "double", "boolean", "char", "String", "List", "Map", "Set"],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "julia",
        aliases: &["jl"],
        line: &["#"],
        block: Some(("#=", "=#")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "function", "end", "if", "elseif", "else", "for", "while", "in", "begin", "let",
            "return", "break", "continue", "module", "baremodule", "using", "import", "export",
            "struct", "mutable", "abstract", "primitive", "type", "macro", "quote", "try",
            "catch", "finally", "throw", "do", "where", "local", "global", "const", "true",
            "false", "nothing", "missing",
        ],
        types: &[
            "Int", "Int8", "Int16", "Int32", "Int64", "UInt", "Float16", "Float32", "Float64",
            "Bool", "Char", "String", "Symbol", "Vector", "Matrix", "Array", "Dict", "Tuple",
        ],
        lits: &["true", "false", "nothing", "missing"],
    },
    Spec {
        name: "solidity",
        aliases: &["sol"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "pragma", "import", "contract", "interface", "library", "abstract", "is", "using",
            "function", "modifier", "event", "error", "struct", "enum", "mapping", "memory",
            "storage", "calldata", "public", "private", "internal", "external", "pure", "view",
            "payable", "virtual", "override", "immutable", "constant", "returns", "return", "if",
            "else", "for", "while", "do", "break", "continue", "throw", "emit", "new", "delete",
            "unchecked", "constructor", "fallback", "receive", "indexed", "anonymous", "assembly",
        ],
        types: &[
            "address", "bool", "string", "bytes", "uint", "int", "uint256", "int256", "uint8",
            "bytes32",
        ],
        lits: &["true", "false", "wei", "ether", "gwei"],
    },
    Spec {
        name: "asm",
        aliases: &["assembly", "nasm", "gas"],
        line: &[";", "#"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: true,
        caps_types: false,
        kw: &[
            "mov", "movzx", "movsx", "lea", "add", "adc", "sub", "sbb", "mul", "imul", "div",
            "idiv", "inc", "dec", "neg", "cmp", "test", "jmp", "je", "jne", "jz", "jnz", "jg",
            "jge", "jl", "jle", "ja", "jae", "jb", "jbe", "call", "ret", "push", "pop", "xor",
            "and", "or", "not", "shl", "shr", "sar", "rol", "ror", "nop", "int", "syscall",
            "leave", "enter", "section", "global", "extern", "db", "dw", "dd", "dq",
        ],
        types: &[
            "rax", "rbx", "rcx", "rdx", "rsi", "rdi", "rbp", "rsp", "r8", "r9", "r10", "r11",
            "r12", "r13", "r14", "r15", "eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp",
            "ax", "bx", "cx", "dx", "al", "ah", "bl", "cl", "dl",
        ],
        lits: &[],
    },
    Spec {
        name: "dockerfile",
        aliases: &["docker"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: true,
        caps_types: false,
        kw: &[
            "from", "run", "cmd", "label", "maintainer", "expose", "env", "add", "copy",
            "entrypoint", "volume", "user", "workdir", "arg", "onbuild", "stopsignal",
            "healthcheck", "shell",
        ],
        types: &[],
        lits: &[],
    },
    Spec {
        name: "makefile",
        aliases: &["make", "mk"],
        line: &["#"],
        block: None,
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "include", "define", "endef", "ifeq", "ifneq", "ifdef", "ifndef", "else", "endif",
            "export", "unexport", "override", "vpath", "PHONY", "DEFAULT_GOAL",
        ],
        types: &[],
        lits: &[],
    },
    Spec {
        name: "graphql",
        aliases: &["gql"],
        line: &["#"],
        block: None,
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "query", "mutation", "subscription", "fragment", "on", "type", "interface", "union",
            "enum", "input", "scalar", "schema", "extend", "directive", "implements", "repeatable",
        ],
        types: &["ID", "Int", "Float", "String", "Boolean"],
        lits: &["true", "false", "null"],
    },
    Spec {
        name: "protobuf",
        aliases: &["proto", "protobuf"],
        line: &["//"],
        block: Some(("/*", "*/")),
        strings: &['"', '\''],
        kind: Kind::Code,
        ci: false,
        caps_types: true,
        kw: &[
            "syntax", "package", "import", "public", "weak", "option", "message", "enum",
            "service", "rpc", "returns", "extends", "oneof", "repeated", "optional", "required",
            "reserved", "map", "to", "max", "stream", "edition",
        ],
        types: &[
            "string", "bytes", "bool", "int32", "int64", "uint32", "uint64", "sint32", "sint64",
            "fixed32", "fixed64", "sfixed32", "sfixed64", "float", "double",
        ],
        lits: &["true", "false"],
    },
    Spec {
        name: "terraform",
        aliases: &["tf", "hcl"],
        line: &["#", "//"],
        block: Some(("/*", "*/")),
        strings: &['"'],
        kind: Kind::Code,
        ci: false,
        caps_types: false,
        kw: &[
            "resource", "data", "variable", "output", "provider", "module", "terraform", "locals",
            "dynamic", "count", "for_each", "for", "in", "if", "depends_on", "lifecycle",
            "provisioner", "backend", "required_providers", "source", "version",
        ],
        types: &["string", "number", "bool", "list", "map", "set", "object", "tuple", "any"],
        lits: &["true", "false", "null"],
    },
];

/// Nombres canónicos de lenguaje para la interfaz.
pub fn language_names() -> Vec<&'static str> {
    LANGS.iter().map(|s| s.name).collect()
}

pub fn find(lang: &str) -> Option<&'static Spec> {
    let l = lang.trim().to_ascii_lowercase();
    if l.is_empty() {
        return None;
    }
    LANGS
        .iter()
        .find(|s| s.name == l || s.aliases.contains(&l.as_str()))
}

fn starts(chars: &[char], i: usize, pat: &str) -> bool {
    let mut k = i;
    for c in pat.chars() {
        if chars.get(k) != Some(&c) {
            return false;
        }
        k += 1;
    }
    true
}

fn is_ident_start(c: char) -> bool {
    c.is_alphabetic() || c == '_' || c == '$'
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_' || c == '$'
}

fn consume_string(chars: &[char], mut i: usize, q: char, multiline: bool) -> usize {
    i += 1;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 2;
            continue;
        }
        if c == q {
            return i + 1;
        }
        if c == '\n' && !multiline {
            return i;
        }
        i += 1;
    }
    chars.len()
}

/// Divide `text` en fragmentos con su tipo. La concatenación reproduce `text`.
pub fn tokens(lang: &str, text: &str) -> Vec<(String, Tok)> {
    let Some(spec) = find(lang) else {
        return vec![(text.to_string(), Tok::Plain)];
    };
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<(String, Tok)> = vec![];
    let mut push = |s: &[char], t: Tok| {
        if s.is_empty() {
            return;
        }
        let st: String = s.iter().collect();
        match out.last_mut() {
            Some((p, pt)) if *pt == t => p.push_str(&st),
            _ => out.push((st, t)),
        }
    };
    let n = chars.len();
    let mut i = 0;
    while i < n {
        let c = chars[i];
        // comentarios
        if let Some((open, close)) = spec.block {
            if starts(&chars, i, open) {
                let mut j = i + open.chars().count();
                while j < n && !starts(&chars, j, close) {
                    j += 1;
                }
                j = (j + close.chars().count()).min(n);
                push(&chars[i..j], Tok::Comment);
                i = j;
                continue;
            }
        }
        if spec.line.iter().any(|p| starts(&chars, i, p))
            && !(spec.name == "powershell" && starts(&chars, i, "<#"))
        {
            let mut j = i;
            while j < n && chars[j] != '\n' {
                j += 1;
            }
            push(&chars[i..j], Tok::Comment);
            i = j;
            continue;
        }
        if spec.kind == Kind::Markup && c == '<' {
            // etiqueta
            let mut j = i + 1;
            push(&chars[i..j], Tok::Keyword);
            if chars.get(j) == Some(&'/')
                || chars.get(j) == Some(&'!')
                || chars.get(j) == Some(&'?')
            {
                push(&chars[j..j + 1], Tok::Keyword);
                j += 1;
            }
            let s = j;
            while j < n
                && (is_ident(chars[j]) || chars[j] == '-' || chars[j] == ':' || chars[j] == '.')
            {
                j += 1;
            }
            push(&chars[s..j], Tok::Keyword);
            // atributos hasta '>'
            while j < n && chars[j] != '>' {
                let ch = chars[j];
                if ch == '"' || ch == '\'' {
                    let e = consume_string(&chars, j, ch, true);
                    push(&chars[j..e], Tok::Str);
                    j = e;
                } else if is_ident_start(ch) {
                    let s2 = j;
                    while j < n && (is_ident(chars[j]) || chars[j] == '-' || chars[j] == ':') {
                        j += 1;
                    }
                    push(&chars[s2..j], Tok::Type);
                } else {
                    push(&chars[j..j + 1], Tok::Plain);
                    j += 1;
                }
            }
            if j < n {
                push(&chars[j..j + 1], Tok::Keyword);
                j += 1;
            }
            i = j;
            continue;
        }
        if spec.kind == Kind::Markup {
            let s = i;
            while i < n && chars[i] != '<' {
                i += 1;
            }
            push(&chars[s..i.max(s + 1).min(n)], Tok::Plain);
            i = i.max(s + 1);
            continue;
        }
        // cadenas
        if spec.strings.contains(&c) {
            if spec.name == "rust" && c == '\'' {
                // carácter o lifetime
                if chars.get(i + 1) == Some(&'\\') {
                    let e = consume_string(&chars, i, '\'', false);
                    push(&chars[i..e], Tok::Str);
                    i = e;
                } else if chars.get(i + 2) == Some(&'\'') {
                    push(&chars[i..i + 3], Tok::Str);
                    i += 3;
                } else {
                    let mut j = i + 1;
                    while j < n && is_ident(chars[j]) {
                        j += 1;
                    }
                    push(&chars[i..j], Tok::Type);
                    i = j;
                }
                continue;
            }
            let triple = spec.name == "python" && starts(&chars, i, &c.to_string().repeat(3));
            let e = if triple {
                let q3 = c.to_string().repeat(3);
                let mut j = i + 3;
                while j < n && !starts(&chars, j, &q3) {
                    j += 1;
                }
                (j + 3).min(n)
            } else {
                consume_string(&chars, i, c, c == '`' || spec.kind == Kind::Json)
            };
            let mut tok = Tok::Str;
            if spec.kind == Kind::Json || spec.name == "yaml" || spec.name == "toml" {
                let mut k = e;
                while k < n && (chars[k] == ' ' || chars[k] == '\t') {
                    k += 1;
                }
                if chars.get(k) == Some(&':') || (spec.name == "toml" && chars.get(k) == Some(&'='))
                {
                    tok = Tok::Type;
                }
            }
            push(&chars[i..e], tok);
            i = e;
            continue;
        }
        // atributos / directivas
        if (spec.name == "rust" && c == '#' && matches!(chars.get(i + 1), Some('[') | Some('!')))
            || (spec.name == "python"
                && c == '@'
                && chars
                    .get(i + 1)
                    .map(|x| is_ident_start(*x))
                    .unwrap_or(false))
        {
            let mut j = i + 1;
            if spec.name == "rust" {
                while j < n && chars[j] != ']' && chars[j] != '\n' {
                    j += 1;
                }
                j = (j + 1).min(n);
            } else {
                while j < n && (is_ident(chars[j]) || chars[j] == '.') {
                    j += 1;
                }
            }
            push(&chars[i..j], Tok::Macro);
            i = j;
            continue;
        }
        if (spec.name == "c" || spec.name == "cpp" || spec.name == "csharp") && c == '#' {
            let mut j = i + 1;
            while j < n && is_ident(chars[j]) {
                j += 1;
            }
            push(&chars[i..j], Tok::Macro);
            i = j;
            continue;
        }
        if spec.name == "css"
            && c == '#'
            && chars
                .get(i + 1)
                .map(|x| x.is_ascii_hexdigit())
                .unwrap_or(false)
        {
            let mut j = i + 1;
            while j < n && chars[j].is_ascii_hexdigit() {
                j += 1;
            }
            push(&chars[i..j], Tok::Number);
            i = j;
            continue;
        }
        // números
        if c.is_ascii_digit()
            || (c == '.'
                && chars
                    .get(i + 1)
                    .map(|x| x.is_ascii_digit())
                    .unwrap_or(false))
        {
            let mut j = i + 1;
            while j < n
                && (chars[j].is_alphanumeric()
                    || chars[j] == '_'
                    || (chars[j] == '.'
                        && chars
                            .get(j + 1)
                            .map(|x| x.is_ascii_digit())
                            .unwrap_or(false)))
            {
                j += 1;
            }
            push(&chars[i..j], Tok::Number);
            i = j;
            continue;
        }
        // identificadores
        if is_ident_start(c) {
            let mut j = i + 1;
            while j < n && (is_ident(chars[j]) || (spec.name == "css" && chars[j] == '-')) {
                j += 1;
            }
            let w: String = chars[i..j].iter().collect();
            let key = if spec.ci {
                w.to_ascii_lowercase()
            } else {
                w.clone()
            };
            let mut k = j;
            while k < n && (chars[k] == ' ' || chars[k] == '\t') {
                k += 1;
            }
            let next = chars.get(j).copied();
            let tok = if spec.kw.contains(&key.as_str()) {
                Tok::Keyword
            } else if spec.lits.contains(&key.as_str()) {
                Tok::Literal
            } else if spec.types.contains(&key.as_str()) {
                Tok::Type
            } else if spec.name == "rust" && next == Some('!') && chars.get(j + 1) != Some(&'=') {
                Tok::Macro
            } else if chars.get(k) == Some(&'(') && spec.name != "css" {
                Tok::Function
            } else if spec.caps_types
                && w.chars().next().map(|x| x.is_uppercase()).unwrap_or(false)
                && w.chars().any(|x| x.is_lowercase())
            {
                Tok::Type
            } else {
                Tok::Plain
            };
            push(&chars[i..j], tok);
            i = j;
            continue;
        }
        push(&chars[i..i + 1], Tok::Plain);
        i += 1;
    }
    out
}
