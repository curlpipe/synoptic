//! Built-in syntax rules and their file-extension registry.

use crate::highlighting::Highlighter;
use std::sync::OnceLock;

/// Creates a built-in highlighter from a case-insensitive extension (without the dot).
///
/// For extensionless files, pass the name, such as "dockerfile" or "makefile".
/// Unknown extensions return an empty highlighter with the requested tab width.
pub fn from_extension(ext: &str, tab_width: usize) -> Option<Highlighter> {
    // Each match arm owns a separate cache, shared by its extension aliases.
    macro_rules! cached {
        ($rules:ident) => {{
            static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
            HIGHLIGHTER.get_or_init($rules)
        }};
    }

    let rules = match ext.to_lowercase().as_str() {
        "rs" => rust_syntax_highlighter(),
        "asm" | "s" => asm_syntax_highlighter(),
        "py" | "pyw" | "pyi" => python_syntax_highlighter(),
        "rb" | "ruby" | "rake" | "gemspec" => ruby_syntax_highlighter(),
        "cgi" | "pm" | "perl" | "pod" => cgi_syntax_highlighter(),
        "lua" => lua_syntax_highlighter(),
        "r" | "rproj" => r_syntax_highlighter(),
        "go" => go_syntax_highlighter(),
        "js" | "mjs" | "cjs" | "jsx" => js_syntax_highlighter(),
        "ts" | "tsx" | "mts" | "cts" => ts_syntax_highlighter(),
        "dart" => dart_syntax_highlighter(),
        "c" | "h" => c_syntax_highlighter(),
        "cpp" | "hpp" | "c++" | "cxx" | "cc" | "hh" | "hxx" | "ixx" => cpp_syntax_highlighter(),
        "cs" | "csproj" => cs_syntax_highlighter(),
        "swift" => swift_syntax_highlighter(),
        "json" => json_syntax_highlighter(),
        "kt" | "kts" => kotlin_syntax_highlighter(),
        "class" | "java" => java_syntax_highlighter(),
        "vb" => vb_syntax_highlighter(),
        "m" => m_syntax_highlighter(),
        "php" => php_syntax_highlighter(),
        "scala" | "sc" => scala_syntax_highlighter(),
        "pl" | "prolog" => prolog_syntax_highlighter(),
        "hs" => haskell_syntax_highlighter(),
        "css" => css_syntax_highlighter(),
        "html" | "htm" | "xhtml" => html_syntax_highlighter(),
        "md" | "markdown" | "mdown" => markdown_syntax_highlighter(),
        "toml" => toml_syntax_highlighter(),
        "yaml" | "yml" => yaml_syntax_highlighter(),
        "csv" => csv_syntax_highlighter(),
        "sh" | "bash" | "bash_profile" | "bashrc" => shell_syntax_highlighter(),
        "sql" | "sqlproj" => sql_syntax_highlighter(),
        "xml" => xml_syntax_highlighter(),
        "nu" => nushell_syntax_highlighter(),
        "tex" => tex_syntax_highlighter(),
        "diff" | "patch" => diff_syntax_highlighter(),
        "ps1" | "psm1" | "psd1" => cached!(powershell),
        "fs" | "fsi" | "fsx" => cached!(fsharp),
        "ml" | "mli" => cached!(ocaml),
        "ex" | "exs" => cached!(elixir),
        "clj" | "cljs" | "cljc" | "edn" => cached!(clojure),
        "jl" => cached!(julia),
        "zig" | "zon" => cached!(zig),
        "groovy" | "gradle" | "gvy" => cached!(groovy),
        "mm" | "objc" => cached!(objective_c),
        "sol" => cached!(solidity),
        "graphql" | "gql" => cached!(graphql),
        "tf" | "tfvars" | "hcl" => cached!(hcl),
        "dockerfile" | "containerfile" => cached!(dockerfile),
        "makefile" | "gnumakefile" | "mk" => cached!(makefile),
        "f" | "for" | "ftn" | "f77" | "f90" | "f95" | "f03" | "f08" | "f18" => cached!(fortran),
        "erl" | "hrl" | "escript" => cached!(erlang),
        "nim" | "nims" | "nimble" => cached!(nim),
        "cr" | "crystal" => cached!(crystal),
        "d" | "di" => cached!(d),
        "v" | "vh" | "sv" | "svh" => cached!(verilog),
        "vlang" | "vsh" => cached!(vlang),
        "tcl" | "tk" => cached!(tcl),
        "lisp" | "lsp" | "cl" | "asd" => cached!(common_lisp),
        "scm" | "ss" | "sld" | "rkt" | "rktd" => cached!(scheme),
        "cmake" | "cmakelists.txt" => cached!(cmake),
        "fish" => cached!(fish),
        "zsh" | "zshrc" | "zshenv" | "zprofile" | "zlogin" | "zlogout" => cached!(zsh),
        "scss" => cached!(scss),
        "sass" => cached!(sass),
        "less" => cached!(less),
        "nix" => cached!(nix),
        "proto" => cached!(protobuf),
        "elm" => cached!(elm),
        "adb" | "ads" | "ada" => cached!(ada),
        "gd" => cached!(gdscript),
        "hx" => cached!(haxe),
        "pas" | "pp" | "dpr" | "lpr" => cached!(pascal),
        "cob" | "cbl" | "cpy" => cached!(cobol),
        "raku" | "rakumod" | "rakutest" | "rakudoc" | "p6" | "pm6" => cached!(raku),
        "jq" => cached!(jq),
        "jsonc" => cached!(jsonc),
        "json5" => cached!(json5),
        "ini" | "cfg" => cached!(ini),
        "env" | ".env" | "dotenv" => cached!(dotenv),
        "nginx" | "nginx.conf" => cached!(nginx),
        "rego" => cached!(rego),
        "cue" => cached!(cue),
        "wgsl" => cached!(wgsl),
        "glsl" | "vert" | "frag" | "geom" | "tesc" | "tese" | "comp" => cached!(glsl),
        "hlsl" | "hlsli" | "fx" | "fxh" => cached!(hlsl),
        "wat" | "wast" => cached!(wat),
        "meson" | "meson.build" | "meson.options" | "meson_options.txt" => cached!(meson),
        _ => return Some(Highlighter::new(tab_width)),
    };
    let mut highlighter = rules.clone();
    highlighter.tab_width = tab_width;
    Some(highlighter)
}

// Registers keyword alternatives that can match inside longer text.
fn add_keywords_no_boundary(h: &mut Highlighter, kw: &[&str]) {
    h.keyword("keyword", &format!(r"(?:{})", kw.join("|")));
}

// Registers keyword alternatives with word boundaries.
fn add_keywords(h: &mut Highlighter, kw: &[&str]) {
    h.keyword("keyword", &format!(r"\b(?:{})\b", kw.join("|")));
}

// Registers keywords without regard to letter case.
fn add_keywords_case_indep(h: &mut Highlighter, kw: &[&str]) {
    h.keyword("keyword", &format!(r"(?i)\b(?:{})\b", kw.join("|")));
}

// Combines rules of one kind while preserving alternative priority.
fn bulk_add(h: &mut Highlighter, name: &str, kw: &[&str]) {
    h.keyword(name, &format!(r"(?:{})", kw.join("|")));
}

// Built-in rule sets compile on first use and share compiled regexes across clones.
fn rust_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"\b(?:0x[\da-fA-F_]+|0o[0-7_]+|0b[01_]+|[0-9][0-9_]*(?:\.[0-9][0-9_]*)?(?:[eE][+-]?[0-9_]+)?)(?:[iu](?:8|16|32|64|128|size)|f(?:32|64))?\b");
        result.keyword("keyword", r"\b(?:gen|raw|safe)\b");
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        for hashes in ["####", "###", "##", "#", ""] {
            result.bounded(
                "string",
                &format!("\\b(?:br|cr|r){hashes}\""),
                &format!("\"{hashes}"),
                false,
            );
        }
        result.bounded("string", "#\"", "\"#", true);
        result.bounded("string", "\"", "\"", true);
        result.bounded("attribute", r"\#\[", r"\]", false);
        result.bounded("attribute", r"\#!\[", r"\]", false);
        result.keyword("namespace", "([a-z_][A-Za-z0-9_]*)::");
        add_keywords(&mut result, &[
            "as", "break", "const", "continue", "char", "crate", "else", "enum", "extern",
            "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut",
            "pub", "ref", "return", "self", "static", "struct", "super", "trait", "type",
            "unsafe", "use", "where", "while", "async", "await", "dyn", "abstract", "become",
            "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual",
            "yield", "try", "'static", "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16",
            "i32", "i64", "i128", "isize", "f32", "f64", "String", "Vec", "str", "Some",
            "bool", "None", "Box", "Result", "Option", "Ok", "Err", "Self", "std",
        ]);
        bulk_add(&mut result, "operator", &[
            "&&", r"\|\|", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=",
            "\\-=", "\\*=", "\\\\=", "==", "!=", "\\?", ">=", "<=", "<", ">", "!",
        ]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        result.keyword("reference", r"'[A-Za-z_]\w*\b");
        bulk_add(&mut result, "digit", &["\\b(\\d+\\.\\d+|\\d+)", "\\b(\\d+\\.\\d+(?:f32|f64))"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "fn\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "fn\\s+([a-z_][A-Za-z0-9_]*)\\s*<.*>\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "struct", &[
            "(?:trait|enum|struct|impl)\\s+([A-Z][A-Za-z0-9_]*)\\s*",
            "impl(?:<.*?>|)\\s+([A-Z][A-Za-z0-9_]*)",
            "([A-Z][A-Za-z0-9_]*)::",
            "([A-Z][A-Za-z0-9_]*)\\s*\\(",
            "impl.*for\\s+([A-Z][A-Za-z0-9_]*)",
            "::\\s*([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "macro", &["\\b([a-z_][a-zA-Z0-9_]*!)", "(\\$[a-z_][A-Za-z0-9_]*)"]);
        bulk_add(&mut result, "reference", &[
            "&", "&str", "&mut", "&self", "&i8", "&i16", "&i32", "&i64", "&i128", "&isize",
            "&u8", "&u16", "&u32", "&u64", "&u128", "&usize", "&f32", "&f64",
        ]);
        result
    })
}

fn asm_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"(?i)\b(?:0x[0-9a-f]+|0b[01]+|[0-9][0-9a-f]*h)\b");
        result.keyword("keyword", r"(?i)\b(?:r(?:1[0-5]|[8-9])[bwd]?|[er](?:ax|bx|cx|dx|si|di|bp|sp)|[xyz]mm\d+|[wx](?:[12]?\d|30)|sp|lr|rip)\b");
        result.keyword("attribute", r"^\s*([.%][A-Za-z_]\w*)");
        result.keyword("operator", r"[,+*\[\]-]");
        result.keyword("keyword", r"(?i)\b(?:lea|push|pop|test|je|jne|jz|jnz|nop|syscall|movq|movzx|shr|shl|ldr|str|adrp|stp|ldp|bl|cbz|cbnz|svc)\b");
        result.keyword("function", r"^\s*([A-Za-z_.$][\w.$]*):");
        result.keyword("comment", "(;.*)$");
        result.keyword("digit", "\\b((?:0x)?\\d+\\.\\d+|\\d+)");
        result.bounded("string", "\"", "\"", true);
        add_keywords_case_indep(
            &mut result,
            &[
                "mov", "add", "sub", "jmp", "call", "ret", "bss", "data", "text", "section",
                "globl", "extern", "db", "eax", "ebx", "ecx", "edx", "esp", "ebp", "int", "xor",
                "imul", "inc", "jle", "cmp", "global", "section", "resb",
            ],
        );
        result
    })
}

fn python_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"(?i)\b(?:0x(?:_?[\da-f])+|0b(?:_?[01])+|0o(?:_?[0-7])+|\d(?:_?\d)*(?:\.(?:\d(?:_?\d)*)?)?(?:e[+-]?\d(?:_?\d)*)?j?)\b");
        add_keywords(&mut result, &["async", "await", "nonlocal", "bytes", "float", "complex", "frozenset"]);
        result.keyword("operator", r":=|\*\*=?|//=|->|<<=?|>>=?|@=|//");
        result.keyword("comment", "(#.*)$");
        for quote in ["\"\"\"", "'''", "\"", "'"] {
            let formatted = format!(r"(?i)\b(?:fr?|rf){quote}");
            let prefixed = format!(r"(?i)\b(?:br?|rb|r|u){quote}");
            result.bounded_interp("string", &formatted, quote, r"\{", r"\}", true);
            result.bounded("string", &prefixed, quote, true);
            result.bounded("string", quote, quote, true);
        }
        add_keywords(&mut result, &[
            "and", "as", "assert", "break", "class", "continue", "def", "del", "elif", "else", "except",
            "exec", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "not",
            "or", "pass", "print", "raise", "return", "try", "while", "with", "yield", "str", "bool",
            "int", "tuple", "list", "dict", "tuple", "len", "None", "input", "type", "set", "range",
            "enumerate", "open", "iter", "min", "max", "dir", "self", "isinstance", "help", "next",
            "super", "match", "case",
        ]);
        result.keyword("attribute", r"^\s*(@[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(\s//\s)", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)",
        ]);
        bulk_add(&mut result, "boolean", &["\\b(True)\\b", "\\b(False)\\b"]);
        bulk_add(&mut result, "function", &[
            "def\\s+([a-z_][A-Za-z0-9_]*)",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn ruby_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"\b(?:0x[\da-fA-F_]+|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d[\d_]*)?)(?:r)?i?\b");
        result.keyword("reference", r"(?:@@?|\$)[A-Za-z_]\w*");
        result.keyword("namespace", r"\b([A-Z]\w*)::");
        result.keyword("operator", r"&\.|\.\.\.?|<=>|===|=~|!~|=>|\*\*=?");
        result.keyword("comment", "(#.*)$");
        result.bounded("comment", "=begin", "=end", false);
        result.bounded_interp("string", "\"", "\"", "#\\{", "\\}", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("string", r"(\:[a-zA-Z_]+)");
        add_keywords(&mut result, &[
            "__ENCODING__", "__LINE__", "__FILE__", "BEGIN", "END", "alias", "and", "begin", "break",
            "case", "class", "def", "defined?", "do", "else", "elsif", "end", "ensure", "for", "if",
            "in", "module", "next", "nil", "not", "or", "redo", "rescue", "retry", "return", "self",
            "super", "then", "undef", "unless", "until", "when", "while", "yield", "extend", "include",
            "attr_reader", "attr_writer", "attr_accessor",
        ]);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "operator", &[
            "!!", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=",
            "==", "!=", "\\?", ">=", "<=", "<", ">", "&&", "\\|\\|", "!", "&", "\\|", "\\^",
            "%",
        ]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "def\\s+([a-z_][A-Za-z0-9_]*)",
            "^\\s*([a-z_][A-Za-z0-9_]*)\\s+[^=]",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn cgi_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("reference", r"(?:[$@%][A-Za-z_]\w*(?:::\w+)*|\$[0-9]+)");
        result.keyword("operator", r"->|=>|=~|!~|<=>|\.\.=|\.{2,3}|\*\*|//=");
        result.bounded("comment", r"^=(?:pod|head[1-6]|over|item|begin|for|encoding)\b", r"^=cut\b", false);
        add_keywords(&mut result, &["state", "given", "when", "default", "say", "unless"]);
        result.keyword("comment", "(#.*)$");
        result.bounded_interp("string", "\"", "\"", r"\$\{", r"\}", true);
        result.bounded("string", "(?:m|s)/", "/", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("string", r"(\:[a-zA-Z_]+)");
        add_keywords(&mut result, &[
            "if", "else", "elsif", "unless", "while", "for", "foreach", "until", "do", "next",
            "last", "goto", "return", "sub", "my", "local", "our", "package", "use", "require",
            "import", "undef", "and", "or", "not", "eq", "ne", "lt", "le", "gt", "ge", "cmp",
            "qw", "scalar", "array", "hash", "undef", "undef", "ref", "bless", "glob", "filehandle",
            "code", "regexp", "integer", "float", "string", "boolean", "reference", "die",
        ]);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)");
        bulk_add(&mut result, "operator", &[
            "!!", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=",
            "==", "!=", "\\?", ">=", "<=", "<", ">", "\\$","&&", "\\|\\|", "!", "&", "\\|",
            "\\^", "(?:\\\\)?%", "\\\\@",
        ]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "sub\\s+([a-z_][A-Za-z0-9_]*)",
            "^\\s*([a-z_][A-Za-z0-9_]*)\\s+[^=]",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn lua_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        for equals in ["", "=", "==", "==="] {
            result.bounded("comment", &format!(r"--\[{equals}\["), &format!(r"\]{equals}\]"), false);
            result.bounded("string", &format!(r"\[{equals}\["), &format!(r"\]{equals}\]"), false);
        }
        result.keyword("digit", r"(?i)\b(?:0x[\da-f]+(?:\.[\da-f]+)?(?:p[+-]?\d+)?|\d+(?:\.\d+)?(?:e[+-]?\d+)?)\b");
        result.keyword("boolean", r"\b(?:true|false)\b");
        result.keyword("attribute", r"<(?:const|close)>");
        result.keyword("operator", r"\.\.\.?|//|::|~=|<<|>>|[&|~^]");

        result.keyword("comment", "(--.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)",
            r"(\+=)", r"(\-=)", r"(\*=)", r"(\\=)", r"(\.\.)", r"(==)", r"(~=)",
            r"(>=)", r"(<=)", r"(<)", r"(>)", r"(#)", r"(<<)", r"(>>)", r"\b(and)\b",
            r"\b(or)\b", r"\b(not)\b",
        ]);
        add_keywords(&mut result, &[
            "break", "do", "else", "elseif", "end", "false", "for", "function", "if", "in",
            "local", "nil", "repeat", "return", "then", "true", "until", "while", "self",
        ]);
        result
    })
}

fn r_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("operator", r"<<-|->>|<-|->|\|>|%[^%\s]*%|:::?|\|\||&&");
        result.keyword("digit", r"(?i)\b(?:0x[\da-f]+(?:\.[\da-f]+)?(?:p[+-]?\d+)?|\d+(?:\.\d+)?(?:e[+-]?\d+)?)[li]?\b");
        result.bounded("reference", "`", "`", true);
        result.keyword("comment", "(#.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        bulk_add(&mut result, "boolean", &["\\b(FALSE)\\b", "\\b(TRUE)\\b"]);
        add_keywords(&mut result, &[
            "if", "else", "repeat", "while", "function", "for", "in", "next", "break", "TRUE",
            "FALSE", "NULL", "Inf", "NaN", "NA", "NA_integer_", "NA_real_", "NA_complex_",
            "NA_character_", r"\.\.\.",
        ]);
        result.keyword("attribute", "@.*$");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "operator", &[
            r"<-", r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(\s//\s)", r"(&)", r"(%)",
            r"(\+=)", r"(\-=)", r"(\*=)", r"(\\=)", r"(\$)", r"(\|)", r"(==)", r"(!=)", r"(>=)",
            r"(<=)", r"(<)", r"(>)", r"(\?)",
        ]);
        bulk_add(&mut result, "function", &[
            "def\\s+([a-z_][A-Za-z0-9_]*)",
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn go_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"(?i)\b(?:0x_?[\da-f][\da-f_]*(?:\.[\da-f_]+)?(?:p[+-]?[\d_]+)?|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:i)?\b");
        result.keyword("operator", r"<-|&\^=?|\.\.\.|\+\+|--|<<=?|>>=?|&&|\|\|");
        result.keyword("struct", r"\btype\s+(\w+)");
        add_keywords(&mut result, &["any", "comparable", "nil", "iota", "uint", "uint8", "uint16", "uint32", "uint64", "uintptr", "make", "new", "len", "cap", "append", "copy", "delete", "clear", "min", "max", "panic", "recover"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "`", "`", false);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        add_keywords(&mut result, &[
            "break", "case", "chan", "const", "continue", "default", "defer", "else", "fallthrough",
            "for", "func", "go", "goto", "if", "import", "interface", "map", "package", "range",
            "return", "select", "struct", "switch", "type", "var", "bool", "byte", "complex64", "complex128",
            "error", "float32", "float64", "int", "int8", "int16", "int32", "int64", "rune", "string",
        ]);
        bulk_add(&mut result, "operator", &[
            ":=", "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=",
            "==", "!=", "\\?", ">=", "<=", "<", ">",
        ]);
        bulk_add(&mut result, "digit", &["\\b(\\d+\\.\\d+|\\d+)", "\\b(\\d+\\.\\d+(?:f32|f64))"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "func\\s+([A-Za-z0-9_]+)\\s*\\(",
            "\\.([A-Za-z0-9_]+)\\s*\\(",
            "([A-Za-z0-9_]+)\\s*\\(",
        ]);
        bulk_add(&mut result, "reference", &["&"]);
        result
    })
}

fn javascript_rules(h: &mut Highlighter) {
    h.bounded("comment", r"/\*", r"\*/", false);
    h.keyword("comment", r"//.*$");
    h.keyword("comment", r"^#!.*$");
    h.bounded("string", "\"", "\"", true);
    h.bounded("string", "'", "'", true);
    h.bounded_interp("string", "\x60", "\x60", r"\$\{", r"\}", true);
    // A regex literal can follow an expression introducer. A bare slash can be division.
    h.keyword(
        "string",
        r"(?:^|[=(:,!&|?;{}\[]|=>|\b(?:return|throw|yield)\b)\s*(/(?:\\.|[^/\\\[\r\n]|\[(?:\\.|[^\]\\\r\n])*\])+/[dgimsuvy]*)",
    );
    h.keyword("operator", r"\?\?=?|\?\.|=>|===|!==|\*\*=?|>>>=?|&&=|\|\|=|\+\+|--|/=?");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f](?:_?[\da-f])*n?|0b[01](?:_?[01])*n?|0o[0-7](?:_?[0-7])*n?|\d(?:_?\d)*n|\d(?:_?\d)*(?:\.\d(?:_?\d)*)?(?:e[+-]?\d(?:_?\d)*)?)\b");
    h.keyword("reference", r"#[A-Za-z_$][\w$]*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("function", r"\b([A-Za-z_$][\w$]*)\s*=\s*(?:async\s+)?(?:\([^)]*\)|[A-Za-z_$][\w$]*)\s*=>");
    add_keywords(h, &["async", "await", "of", "from", "get", "set", "BigInt", "Promise", "Symbol", "Map", "Set"]);
}

fn js_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        javascript_rules(&mut result);
        add_keywords(&mut result, &[
            "abstract", "arguments", "await", "boolean", "break", "byte", "case", "catch", "char",
            "class", "const", "continue", "debugger", "default", "delete", "do", "double", "else",
            "enum", "eval", "export", "extends", "final", "finally", "float", "for", "of", "function",
            "goto", "if", "implements", "import", "in", "instanceof", "int", "interface", "let", "long",
            "native", "new", "null", "package", "private", "protected", "public", "return", "short",
            "static", "super", "switch", "synchronized", "this", "throw", "throws", "transient", "try",
            "typeof", "var", "void", "volatile", "console", "while", "with", "yield", "undefined", "NaN",
            "-Infinity", "Infinity",
        ]);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "function\\s+([a-z_][A-Za-z0-9_]*)",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)",
            r"(>)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        result
    })
}

fn ts_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        javascript_rules(&mut result);
        result.keyword("attribute", r"@[A-Za-z_$][\w$]*");
        result.keyword("struct", r"\b(?:interface|type|enum)\s+([A-Za-z_$][\w$]*)");
        add_keywords(&mut result, &["satisfies", "override", "accessor", "out", "bigint", "intrinsic"]);
        add_keywords(&mut result, &[
            "abstract", "any", "as", "asserts", "boolean", "break", "case", "catch", "class", "const", "constructor",
            "continue", "debugger", "declare", "default", "delete", "do", "else", "enum", "export", "extends", "false",
            "finally", "for", "from", "function", "get", "if", "implements", "import", "in", "infer", "instanceof",
            "interface", "is", "keyof", "let", "module", "namespace", "never", "new", "null", "number", "object", "package",
            "private", "protected", "public", "readonly", "require", "global", "return", "set", "static", "string",
            "super", "switch", "symbol", "this", "throw", "true", "try", "type", "typeof", "undefined", "unique", "unknown",
            "var", "void", "while", "with", "yield",
        ]);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "class\\s+([A-Za-z0-9_]+)");
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "function\\s+([a-z_][A-Za-z0-9_]*)",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        result
    })
}

fn dart_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("attribute", r"@[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*");
        result.keyword("operator", r"\?\?=?|\?\.|\?\.\.|\.\.\.?|=>|~/=?|>>>=?");
        result.bounded("string", "\\br\"\"\"", "\"\"\"", false);
        result.bounded("string", r"\br'''", "'''", false);
        result.bounded("string", r#"\br""#, "\"", false);
        result.bounded("string", r"\br'", "'", false);
        add_keywords(&mut result, &["base", "sealed", "augment", "when", "String", "Record", "Never"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "//.*$");
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded("string", "\'\'\'", "\'\'\'", true);
        result.bounded_interp("string", "\"", "\"", "\\$\\{", "\\}", true);
        result.bounded("string", "\'", "\'", true);
        add_keywords(&mut result, &[
            "abstract", "as", "assert", "async", "await", "break", "case", "catch", "class", "const", "continue", "covariant", "default",
            "deferred", "do", "dynamic", "else", "enum", "export", "extends", "extension", "external", "factory", "false", "final", "finally",
            "for", "Function", "get", "hide", "if", "implements", "import", "in", "inout", "interface", "is", "late", "library", "mixin",
            "new", "null", "on", "operator", "out", "part", "required", "rethrow", "return", "set", "show", "static", "super", "switch",
            "sync", "this", "throw", "true", "try", "typedef", "var", "void", "while", "with", "yield", "int", "double", "num", "string",
        ]);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]+)");
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "\\b([a-z_][A-Za-z0-9_]*)(?:<[A-Za-z_]*>)?\\s*\\(",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", "~/", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)",
            r"(>)", "\\?", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", "\\?\\?",
        ]);
        result
    })
}

fn c_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        add_keywords(&mut result, &["inline", "restrict", "_Alignas", "_Alignof", "_Atomic", "_Generic", "_Noreturn", "_Static_assert", "_Thread_local", "_BitInt", "alignas", "alignof", "constexpr", "nullptr", "static_assert", "thread_local", "typeof", "typeof_unqual"]);
        result.keyword("struct", r"\b(?:struct|union|enum)\s+([A-Za-z_]\w*)");
        result.keyword("operator", r"->|\+\+|--|<<=?|>>=?|##|\|");
        c_family_numbers(&mut result);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        add_keywords(&mut result, &[
            "auto", "break", "case", "char", "const", "continue", "default", "do", "double",
            "else", "enum", "extern", "float", "for", "goto", "if", "int", "long", "register",
            "return", "short", "signed", "sizeof", "static", "struct", "switch", "typedef",
            "union", "unsigned", "void", "volatile", "while", "printf", "fscanf", "scanf",
            "fputsf", "exit", "stderr", "malloc", "calloc", "bool", "realloc", "free",
            "strlen", "size_t",
        ]);
        result.keyword("struct", "\\}\\s+([A-Za-z0-9_]+)\\s*");
        result.keyword("attribute", r"^\s*(#\s*[A-Za-z_]\w*)");
        result.keyword("header", r#"^\s*#\s*include\s*(<[^>]+>|"[^"]+")"#);
        bulk_add(&mut result, "digit", &["\\b(\\d+\\.\\d+|\\d+)", "\\b(\\d+\\.\\d+(?:f|))"]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "(int|bool|void|char|double|long|short|size_t)\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)",
            r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        result
    })
}

fn cpp_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("namespace", r"\b([a-z_]\w*)::");
        result.keyword("operator", r"<=>|->\*?|\.\*|\+\+|--|<<=?|>>=?|\|");
        result.bounded("attribute", r"\[\[", r"\]\]", false);
        result.bounded("string", r#"\b(?:u8|[uUL])?R"\("#, r#"\)""#, false);
        add_keywords(&mut result, &["module", "import", "final", "override"]);
        c_family_numbers(&mut result);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        add_keywords(&mut result, &[
            "alignas", "alignof", "and", "and_eq", "asm", "auto", "bitand", "bitor", "bool", "break", "case",
            "catch", "char", "char8_t", "char16_t", "char32_t", "class", "compl", "concept", "const", "consteval", "constexpr",
            "constinit", "const_cast", "continue", "co_await", "co_return", "co_yield", "decltype", "default",
            "delete", "do", "double", "dynamic_cast", "else", "enum", "explicit", "export", "extern", "false", "float",
            "for", "friend", "goto", "if", "inline", "int", "long", "mutable", "namespace", "new", "noexcept", "not", "not_eq",
            "nullptr", "operator", "or", "or_eq", "private", "protected", "public", "register", "reinterpret_cast", "requires", "return",
            "short", "signed", "sizeof", "static", "static_assert", "static_cast", "struct", "switch", "template", "this",
            "thread_local", "throw", "true", "try", "typedef", "typeid", "typename", "union", "unsigned", "using", "virtual",
            "void", "volatile", "wchar_t", "while", "xor", "xor_eq", "std", "string",
        ]);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)");
        result.keyword("attribute", "^\\s*(#[a-zA-Z_]+)\\s*");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)",
            r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(\|)", r"(&)", r"(\^)", r"(~)",
        ]);
        result.keyword("header", r#"^\s*#\s*include\s*(<[^>]+>|"[^"]+")"#);
        bulk_add(&mut result, "digit", &["\\b(\\d+\\.\\d+|\\d+)", "\\b(\\d+\\.\\d+(?:f|))"]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "(int|bool|void|char|double|long|short|size_t)\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        result
    })
}

fn c_family_numbers(h: &mut Highlighter) {
    h.keyword("digit", r"(?i)\b(?:0x[\da-f']+(?:\.[\da-f']+)?(?:p[+-]?[\d']+)?|0b[01']+|\d[\d']*(?:\.[\d']+)?(?:e[+-]?[\d']+)?)(?:u(?:ll?|z)?|(?:ll?|z)u?|f(?:16|32|64|128)?|bf16)?\b");
}

fn cs_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"\"\"", "\"\"\"", false);
        result.bounded_interp("string", r#"\$""#, "\"", r"\{", r"\}", true);
        result.bounded("string", r#"@""#, "\"", false);
        result.keyword("operator", r"\?\?=?|\?\.|=>|\.\.|>>>=?|\|");
        result.keyword("digit", r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:ul?|lu?|[fdm])?\b");
        result.keyword("attribute", r"^\s*(\[[A-Z]\w*(?:\([^\]]*\))?\])");
        add_keywords(&mut result, &["record", "init", "required", "file", "scoped", "notnull", "nint", "nuint"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        add_keywords(&mut result, &[
            "abstract", "as", "base", "bool", "break", "byte", "case", "catch", "char", "checked",
            "class", "const", "continue", "decimal", "default", "delegate", "do", "double", "else",
            "enum", "event", "explicit", "extern", "false", "finally", "fixed", "float", "for",
            "foreach", "goto", "if", "implicit", "in", "int", "interface", "internal", "is", "lock",
            "long", "namespace", "new", "null", "object", "operator", "out", "override", "params",
            "private", "protected", "public", "readonly", "ref", "return", "sbyte", "sealed",
            "short", "sizeof", "stackalloc", "static", "string", "struct", "switch", "this", "throw",
            "true", "try", "typeof", "uint", "ulong", "unchecked", "unsafe", "ushort", "using",
            "using", "static", "virtual", "void", "volatile", "while", "add", "alias", "ascending", "async",
            "await", "by", "descending", "dynamic", "equals", "from", "get", "global", "group",
            "into", "join", "let", "nameof", "on", "orderby", "partial", "remove", "select", "set",
            "unmanaged", "value", "var", "when", "where", "with", "yield",
        ]);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)",
            r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(\|)", r"(&)", r"(\^)", r"(~)",
        ]);
        bulk_add(&mut result, "digit", &["\\b(\\d+\\.\\d+|\\d+)", "\\b(\\d+\\.\\d+(?:f|m|))"]);
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "(int|bool|void|char|double|long|short|size_t)\\s+([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        result
    })
}

fn swift_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"(?i)\b(?:0x[\da-f_]+(?:\.[\da-f_]+)?(?:p[+-]?[\d_]+)?|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)\b");
        result.keyword("attribute", r"[@#][A-Za-z_]\w*");
        result.keyword("operator", r"\.\.\.|\.\.<|\?\?|===|!==|&&|\|\||->");
        add_keywords(&mut result, &["actor", "async", "await", "throws", "rethrows", "nonisolated", "isolated", "some", "any", "borrowing", "consuming", "package"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded_interp("string", "#\"", "\"#", "\\\\#?\\(", "\\)", true);
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded_interp("string", "\"", "\"", "\\\\\\(", "\\)", true);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        add_keywords(&mut result, &[
            "associatedtype", "class", "deinit", "enum", "extension", "fileprivate", "func",
            "import", "init", "inout", "internal", "let", "open", "operator", "private",
            "protocol", "public", "static", "struct", "subscript", "typealias", "var", "break",
            "case", "continue", "default", "defer", "do", "else", "fallthrough", "for", "guard",
            "if", "in", "repeat", "return", "switch", "where", "while", "as", "catch", "throw",
            "try", "Any", "false", "is", "nil", "super", "self", "Self", "true", "associativity",
            "convenience", "dynamic", "didSet", "final", "get", "infix", "indirect", "lazy", "left",
            "mutating", "none", "nonmutating", "optional", "override", "postfix", "precedence", "prefix",
            "Protocol", "required", "right", "set", "Type", "unowned", "weak", "willSet", "Int",
            "String", "Double", "Optional", "endif",
        ]);
        bulk_add(&mut result, "operator", &[
            "=", "\\+", "\\-", "\\*", "[^/](/)[^/]", "\\+=", "\\-=", "\\*=", "\\\\=", "==",
            "!=", "\\?", ">=", "<=", "<", ">", "!",
        ]);
        bulk_add(&mut result, "digit", &["\\b(\\d+\\.\\d+|\\d+)", "\\b(\\d+\\.\\d+(?:f32|f64))"]);
        bulk_add(&mut result, "boolean", &["\\b(true)\\b", "\\b(false)\\b"]);
        bulk_add(&mut result, "function", &[
            "func\\s+([a-z_][A-Za-z0-9_]*)\\s*(?:\\(|<)",
            "\\.([a-z_][A-Za-z0-9_]*)\\s*\\(",
            "([a-z_][A-Za-z0-9_]*)\\s*\\(",
        ]);
        result
    })
}

fn json_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?");
        result.keyword("operator", r"[{}\[\]:,]");
        result.bounded("string", "\"", "\"", true);
        result.keyword("keyword", r"\b(null)\b");
        result.keyword("boolean", "\\b(true|false)\\b");
        result
    })
}

fn kotlin_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("digit", r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:ul?|l|f)?\b");
        result.keyword("operator", r"\?:|\?\.|!!|::|->|\.\.<|\.\.|!==|===");
        result.keyword("character", r"'(?:[^'\\]|\\(?:u[\da-fA-F]{4}|.))'");
        add_keywords(&mut result, &["context", "crossinline", "noinline", "reified", "value", "out", "init", "by", "where"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded_interp("string", "\"\"\"", "\"\"\"", r"\$\{", r"\}", false);
        result.bounded_interp("string", "\"", "\"", r"\$\{", r"\}", true);
        result.keyword("attribute", r"@\w+");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "abstract", "actual", "annotation", "companion", "constructor", "enum", "external", "expect",
            "final", "fun", "inline", "inner", "interface", "internal", "private", "protected", "public",
            "sealed", "suspend", "tailrec", "vararg", "as", "break", "class", "continue", "do", "else",
            "false", "for", "if", "in", "is", "null", "object", "infix", "package", "return", "super", "this",
            "throw", "true", "try", "data", "typealias", "typeof", "val", "when", "while", "var", "operator",
            "override",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\{",
        ]);
        result
    })
}

fn java_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.keyword("character", r"'(?:[^'\\]|\\(?:u[\da-fA-F]{4}|[0-7]{1,3}|.))'");
        result.keyword("operator", r"->|::|\+\+|--|>>>=?|&=|\|=|\^=");
        add_keywords(&mut result, &["record", "sealed", "non-sealed", "permits", "yield", "when", "module", "exports", "opens", "requires", "transitive", "provides", "uses", "to", "with"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded("string", "\"", "\"", true);
        result.keyword("attribute", r"@\w+");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const", "continue",
            "default", "do", "double", "else", "enum", "extends", "final", "finally", "float", "for", "if", "goto",
            "implements", "import", "instanceof", "int", "interface", "long", "native", "new", "package", "private",
            "protected", "public", "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this",
            "throw", "throws", "transient", "try", "var", "void", "volatile", "while", "null",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn vb_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", r"(?i)(?:^|:)\s*(rem(?:\s.*)?$)");
        result.keyword("digit", r"(?i)&(?:h[\da-f_]+|o[0-7_]+|b[01_]+)\b");
        result.keyword("boolean", r"(?i)\b(?:true|false)\b");
        result.keyword("attribute", r"(?i)^\s*(#(?:if|elseif|else|end\s+if|const|region|end\s+region)\b)");
        result.keyword("operator", r"<>|\?\.|\\=?|\^|&");
        result.keyword("comment", "('.*)$");
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "function", &["\\b([A-Za-z0-9_\\?!]*)\\s*\\("]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords_case_indep(&mut result, &[
            "AddHandler", "AddressOf", "Alias", "And", "AndAlso", "Ansi", "As", "Assembly", "Auto", "Boolean",
            "ByRef", "Byte", "ByVal", "Call", "Case", "Catch", "CBool", "CByte", "CChar", "CDate", "CDec", "CDbl",
            "Char", "CInt", "Class", "CLng", "CObj", "Const", "CShort", "CSng", "CStr", "CType", "Date", "Decimal",
            "Declare", "Default", "Delegate", "Dim", "DirectCast", "Do", "Double", "Each", "Else", "ElseIf", "End",
            "Enum", "Erase", "Error", "Event", "Exit", "False", "Finally", "For", "Friend", "Function", "Get", "GetType",
            "GoSub", "GoTo", "Handles", "If", "Implements", "Imports", "In", "Inherits", "Integer", "Interface",
            "Is", "IsNot", "Let", "Lib", "Like", "Long", "Loop", "Me", "Mod", "Module", "MustInherit", "MustOverride",
            "MyBase", "MyClass", "Namespace", "Narrowing", "New", "Next", "Not", "Nothing", "NotInheritable",
            "NotOverridable", "Object", "Of", "On", "Operator", "Option", "Optional", "Or", "OrElse", "Out", "Overloads",
            "Overridable", "Overrides", "ParamArray", "Partial", "Private", "Property", "Protected", "Public", "RaiseEvent",
            "ReadOnly", "ReDim", "REM", "RemoveHandler", "Resume", "Return", "SByte", "Select", "Set", "Shadows", "Shared",
            "Short", "Single", "Static", "Step", "Stop", "String", "Structure", "Sub", "SyncLock", "Then", "Throw", "To",
            "True", "Try", "TryCast", "TypeOf", "UInteger", "ULong", "UShort", "Using", "Variant", "Wend", "When", "While",
            "Widening", "With", "WithEvents", "WriteOnly", "Xor", "Console",
        ]);
        result
    })
}

fn m_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("comment", r"^\s*(%%.*)$");
        result.bounded("string", "\"", "\"", false);
        result.keyword("operator", r"\.[*/\\^']|[~]=|\\|:");
        result.keyword("reference", r"@[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*");
        add_keywords(&mut result, &["arguments", "enumeration", "events", "methods"]);
        result.bounded("comment", "%\\{", "%\\}", true);
        result.keyword("comment", "(%.*)$");
        result.bounded("string", "\'", "\'", true);
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)",
            r"(\*=)", r"(\\=)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)",
            r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "break", "case", "catch", "classdef", "continue", "else", "elseif", "end", "for", "function",
            "global", "if", "otherwise", "parfor", "persistent", "return", "spmd", "switch", "try", "while",
            "inf", "nan", "int8", "int16", "int32", "int64", "uint8", "uint16", "uint32", "uint64", "single",
            "double", "char", "string", "cell", "struct", "table", "datetime", "properties", "NaN", "max",
            "min", "length", "sort", "sum", "prod", "mode", "median", "mean", "std", "pi", "randi", "randn",
            "rand", "clf", "shg", "close", "path", "addpath", "rmpath", "cd", "grid", "on", "axis", "square",
            "equal", "off", "hold", "help", "doc", "lookfor", "profile", "viewer", "clc", "diary", "ctrl-c", "who",
            "whos", "clear", "load", "format", "short", "long", "bank",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result
    })
}

fn php_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("attribute", r"#\[", r"\]", false);
        result.keyword("reference", r"\$[A-Za-z_]\w*");
        result.keyword("operator", r"\?->|\?\?=?|<=>|===|!==|=>|::|\.\.=|\.\.\.|\*\*=?|\.=|<\?=");
        add_keywords(&mut result, &["enum", "match", "fn", "readonly", "yield", "finally", "never", "mixed"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.keyword("comment", "(#.*)$");
        result.bounded_interp("string", "\"", "\"", r"(?:\{\$|\$\{)", r"\}", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("boolean", "\\b(true|false|TRUE|FALSE)\\b");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        add_keywords(&mut result, &[
            "__halt_compiler", "abstract", "and", "array", "as", "break", "callable", "case",
            "catch", "class", "clone", "const", "continue", "declare", "default", "die", "do",
            "echo", "else", "elseif", "empty", "enddeclare", "endfor", "endforeach", "endif", 
            "endswitch", "endwhile", "eval", "exit", "extends", "final", "finally", "for", 
            "foreach", "function", "global", "goto", "if", "implements", "include", "include_once",
            "instanceof", "insteadof", "interface", "isset", "list", "namespace", "new", "or",
            "print", "private", "protected", "public", "require", "require_once", "return", "static",
            "switch", "throw", "trait", "try", "unset", "use", "var", "while", "xor",
            "__CLASS__", "__DIR__", "__FILE__", "__FUNCTION__", "__LINE__", "__METHOD__",
            "__NAMESPACE__", "__TRAIT__", "null",
        ]);
        result.keyword("keyword", r"<\?php");
        result.keyword("keyword", r"\?>");
        bulk_add(&mut result, "operator", &[
            r"(->)", r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(\?)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)",
            r"(>)", r"(\$)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(\.)",
        ]);
        result
    })
}

fn scala_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("attribute", r"@[A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*");
        result.bounded_interp("string", r#"\b[fs]""""#, "\"\"\"", r"\$\{", r"\}", true);
        result.keyword("operator", r"=>|<-|<:|>:|<%|\?=>|=>>|::");
        add_keywords(&mut result, &["given", "using", "enum", "export", "extension", "opaque", "inline", "transparent", "end", "derives", "open", "then"]);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.keyword("comment", "(//.*)$");
        result.bounded_interp("string", "f\"", "\"", "\\$\\{", "\\}", true);
        result.bounded_interp("string", "s\"", "\"", "\\$\\{", "\\}", true);
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded("string", "raw\"", "\"", true);
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        result.keyword("boolean", "\\b(true|false)\\b");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)", r"(\*=)", r"(\\=)",
            r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S",
        ]);
        add_keywords(&mut result, &[
            "abstract", "case", "catch", "class", "def", "do", "else", "extends", "false", "final", "finally",
            "for", "forSome", "if", "implicit", "import", "lazy", "macro", "match", "new", "null", "object",
            "override", "package", "private", "protected", "return", "sealed", "super", "this", "throw", "trait",
            "try", "true", "type", "val", "var", "while", "with", "yield", "Boolean", "Byte", "Char", "Double",
            "Float", "Int", "Long", "Short", "String", "Unit", "Any", "AnyVal", "AnyRef", "Nothing", "Null",
            "foreach", "map", "println", "to", "by",
        ]);
        bulk_add(&mut result, "function", &[
            "\\.([a-z_][A-Za-z0-9_\\?!]*)\\s*",
            "\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\(",
        ]);
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        result
    })
}

fn prolog_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.bounded("string", "'", "'", true);
        result.bounded("string", "`", "`", true);
        result.keyword("operator", r":-|\?-|-->|\\\+|=\.\.|=:=|=\\=|\\==|\\=|==|->|=<|\*\*");
        result.keyword("reference", r"\b_\w*");
        result.keyword("comment", "(\\%.*)$");
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("struct", "\\b([A-Z][A-Za-z0-9_]*)\\b");
        add_keywords_no_boundary(&mut result, &[",", r"\.", ";", "!"]);
        add_keywords(&mut result, &[
            "is", "not", "fail", "repeat", "call", "cut",
            "assert", "asserta", "assertz", "retract", "abolish", "dynamic", "consult", "listing", "op",
            "assertions", "clauses", "predicate", "query", "rule", "fact", "variable", "atom", "number",
            "list", "compound", "ground", "callable", "atom", "number", "integer", "float", "variable",
            "list", "compound",
        ]);
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(<)", r"(>)",
        ]);
        bulk_add(&mut result, "function", &["\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\("]);
        result
    })
}

fn haskell_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("attribute", r"\{-#", r"#-\}", false);
        result.keyword("operator", r"::|=>|\+\+|!!|>>=|>>|=<<|<\$>|<\*>|<\$|\$!");
        result.keyword("namespace", r"\b([A-Z]\w*(?:\.[A-Z]\w*)*)\.");
        add_keywords(&mut result, &["forall", "family", "pattern", "role", "stock", "anyclass", "via", "mdo", "rec"]);
        result.keyword("comment", "(\\-\\-.*)$");
        result.bounded("comment", "\\{-", "-\\}", true);
        result.bounded("string", "\"", "\"", true);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("boolean", "\\b(True|False)\\b");
        bulk_add(&mut result, "character", &[r"'[^\\]'", "'\\\\.'"]);
        bulk_add(&mut result, "operator", &[
            "->", "\\$", "`.*`", "<-", "<", ">", "&&", "\\|\\|", "\\\\", "\\:",
            "=", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(/=)", "!", "\\.", "\\|", r"(==)", r"(!=)", r"(>=)",
            r"(<=)", "_", r"(<<)", r"(>>)", r"(!)\S", "\\band\\b", "\\bor\\b", "\\bnot\\b",
        ]);
        add_keywords(&mut result, &[
            "module", "import", "as", "qualified", "hiding", "do", "case", "of", "let", "in", "if", "then", "else",
            "data", "type", "newtype", "deriving", "class", "instance", "where", "foreign", "export", "ccall",
            "stdcall", "capi", "prim", "safe", "unsafe", "otherwise", "head", "tail", "last", "init", "null",
            "length", "return", "map", "filter", "foldl", "foldr", "zip", "zipWith", "take", "drop", "reverse",
            "concat", "concatMap", "maximum", "minimum", "elem", "notElem", "sum", "array", "product", "scanl",
            "scanr", "replicate", "cycle", "repeat", "iterate", "fst", "snd", "id", "Maybe", "Either", "Bool",
            "Char", "String", "putStrLn", "getLine", "Just", "Nothing", "for", "Int", "Integer", "Float",
            "Double", "Ordering", "IO", "Functor", "Applicative", "Monad",
        ]);
        result.keyword("function", "^[a-z][a-zA-Z0-9]*");
        result
    })
}

fn css_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        css_rules(&mut result);
        result
    })
}

fn css_rules(result: &mut Highlighter) {
    result.bounded("string", "'", "'", true);
    result.keyword("attribute", r"@[A-Za-z][\w-]*");
    // Keep the whole dashed identifier ahead of matches for shorter CSS keywords.
    result.keyword(
        "attribute",
        r"(?:^|[^\w\\-])(--(?:[\w-]|[^\x00-\x7F]|\\(?:[0-9a-fA-F]{1,6}[ \t]?|[^\r\n]))+)",
    );
    result.keyword("attribute", r"\.[A-Za-z_-][\w-]*|::?-?[A-Za-z_][\w-]*");
    result.keyword("attribute", r"(#[A-Za-z_-][\w-]*)\s*\{");
    result.keyword("digit", r"(?i)#(?:[\da-f]{8}|[\da-f]{6}|[\da-f]{4}|[\da-f]{3})\b");
    result.keyword("attribute", r"#[A-Za-z_-][\w-]*");
    result.keyword("digit", r"(?i)[+-]?(?:\d*\.\d+|\d+)(?:e[+-]?\d+)?(?:%|[a-z]+\b)?");
    result.keyword("function", r"([\w-]+)\(");
    result.keyword("keyword", r"(?:^|[\s{;(])(-?[A-Za-z][\w-]*)\s*:");
    result.keyword("keyword", r"(?i)!\s*important\b");
    result.keyword("operator", r"[~|^$*]?=|[+>~]");
    result.bounded("comment", r"/\*", r"\*/", false);
    result.bounded("string", "\"", "\"", true);
    add_keywords(result, &["from", "to", "rotate", "none"]);
    result.keyword("boolean", "\\b(true|false)\\b");
    add_keywords(result, &[
        "a", "abbr", "address", "area", "article", "aside", "audio", "b", "base", "bdi", "bdo", "blockquote",
        "body", "br", "button", "canvas", "caption", "cite", "code", "col", "colgroup", "data", "datalist",
        "dd", "del", "details", "dfn", "dialog", "div", "dl", "dt", "em", "embed", "fieldset", "figcaption",
        "figure", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6", "head", "header", "hgroup", "hr",
        "html", "i", "iframe", "img", "input", "ins", "kbd", "label", "legend", "li", "link", "main", "map",
        "mark", "meta", "meter", "nav", "noscript", "object", "ol", "optgroup", "option", "output", "p",
        "param", "picture", "pre", "progress", "q", "rb", "rp", "rt", "rtc", "ruby", "s", "samp", "script",
        "section", "select", "slot", "small", "source", "span", "strong", "style", "sub", "summary", "sup", 
        "table", "tbody", "td", "template", "textarea", "tfoot", "th", "thead", "time", "title", "tr", "track",
        "u", "ul", "var", "video", "wbr", "svg",
    ]);
    add_keywords(result, &[
        "-webkit-touch-callout", "-webkit-user-select", "-moz-user-select", "-ms-user-select",
        "user-select", "transform", "border-radius", "border-right", "border-left", "border-top",
        "border-bottom", "border", "content", "display", "height", "width", "margin-top", "margin-bottom",
        "margin-left", "margin-right", "margin", "pointer-events", "position", "top", "transform-origin",
        "-moz-appearance", "-webkit-appearance", "cursor", "flex-grow", "flex-shrink", "font-size",
        "max-height", "max-width", "min-height", "min-width", "outline", "vertical-align", "background-color", 
        "background-image", "background-position", "background-repeat", "background-size", "background",
        "animation", "border-(?:left|right|top|bottom)-color", "border-(?:left|right|top|bottom)-radius",
        "border-(?:left|right|top|bottom)-width", "border-(?:left|right|top|bottom)-style", "align-items",
        "box-shadow", "justify-content", "line-height", "padding", "padding-(?:left|bottom|right|top)", "font-weight",
        "list-style", "box-sizing", "text-align", "bottom", "overflow-x", "overflow-y", "text-rendering",
        "-moz-osx-font-smoothing", "-webkit-font-smoothing", "text-size-adjust", "font-family", "color",
        "text-decoration", "font-style", "word-wrap", "white-space", "-webkit-overflow-scrolling",
        "clear", "float", "overflow", "!important", "text-transform", "clip", "visibility", "border-color",
        "opacity", "flex-wrap", "border-(?:top|bottom)-(?:left|right)-radius", "z-index", "word-break", "letter-spacing",
        "text-transform", "resize", "flex-direction", "order", "border-style", "border-width", "text-overflow",
        "flex-basis", "-ms-overflow-y", "-ms-overflow-x", "transition-duration", "transition-property", 
        "transition-timing-function", "(flex)[^-]", "-webkit-text-decoration-style", "-apple-system", "sans-serif",
        "left", "right", "bottom", "top", "font", "tab-size", "text-shadow",
    ]);
}

fn html_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", "<!--", "-->", false);
        markup_attribute_strings(&mut result);
        result.keyword("string", r#"=\s*([^\s"'=<>`]+)"#);
        result.keyword("keyword", r"(?i)</?([A-Za-z][\w:.-]*)|<!([A-Za-z][\w-]*)");
        result.keyword("attribute", r"\b([A-Za-z_:][\w:.-]*)\s*=");
        result.keyword("attribute", r"(?i)\s+(allowfullscreen|async|autofocus|autoplay|checked|controls|default|defer|disabled|hidden|inert|ismap|loop|multiple|muted|nomodule|novalidate|open|playsinline|readonly|required|reversed|selected)\b");
        result.keyword("reference", r"&(?:#[0-9]+|#[xX][\da-fA-F]+|[A-Za-z][A-Za-z0-9]+);");
        result.keyword("operator", "=");
        result.keyword("tag", r"</|/>|<!|[<>]");
        result
    })
}

fn markdown_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("heading", r"^ {0,3}(?:#{1,6}(?:[ \t].*)?|=+\s*)$");
        result.keyword("linebreak", r"^\s*(?:-{3,}|\*{3,}|_{3,})\s*$");
        result.keyword("list", r"^\s*((?:[-+*]|\d{1,9}[.)])\s+(?:\[[ xX]\]\s+)?)[^\s]");
        result.bounded("block", r"^ {0,3}~{3,}.*$", r"^ {0,3}~{3,}\s*$", false);
        result.bounded("bold", "__", "__", true);
        result.bounded("comment", "<!--", "-->", false);
        result.keyword("quote", r"^ {0,3}(>.*)$");
        result.bounded("bold", "\\*\\*", "\\*\\*", true);
        result.bounded("italic", "\\*", "\\*", true);
        result.bounded("strikethrough", "~~", "~~", true);
        result.bounded("image", "!\\[", "\\]", true);
        result.bounded("link", "\\[", "\\]", true);
        result.bounded("math", "\\$\\$", "\\$\\$", false);
        result.bounded("math", "\\$", "\\$", false);
        result.bounded("block", "```", "```", false);
        result.bounded("block", "`", "`", true);
        result.keyword("link", r"\b(?:https?://|www\.)\S+\b");
        result
    })
}

fn toml_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"\"\"", "\"\"\"", true);
        result.bounded("string", "'''", "'''", false);
        result.keyword("key", r"(?:^|[{,])\s*([A-Za-z0-9_-]+(?:\s*\.\s*[A-Za-z0-9_-]+)*)\s*=");
        result.keyword("operator", r"=");
        result.keyword("digit", r"\b\d{4}-\d{2}-\d{2}(?:(?:[Tt ]\d{2}:\d{2}:\d{2})(?:\.\d+)?(?:[Zz]|[+-]\d{2}:\d{2})?)?\b|\b\d{2}:\d{2}:\d{2}(?:\.\d+)?\b");
        result.keyword("digit", r"\b0(?:x[\da-fA-F_]+|o[0-7_]+|b[01_]+)\b");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("table", r"^(\[.*\])");
        bulk_add(&mut result, "digit", &[
            r"(?:=|\[|,)\s*(0x[a-fA-F]+)",
            r"(?:=|\[|,)\s*(0o[0-7]+)",
            r"(?:=|\[|,)\s*(0b[0-1]+)",
            r"(?:=|\[|,)\s*((?:\+|-)?[0-9]+(?:\.[0-9]+)?(?:e|E)(?:\+|-)?[0-9]+)",
            r"(?:=|\[|,)\s*((?:\+|-)?[0-9_]+(?:\.[0-9]+)?)",
        ]);
        add_keywords(&mut result, &["inf", "nan"]);
        result
    })
}

fn yaml_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("tag", r"(?:^|\s)(![!A-Za-z][\w!:/.-]*)");
        result.keyword("reference", r"(?:^|\s)([&*][\w.-]+)");
        result.keyword("operator", r"^(?:---|\.\.\.)\s*$|^\s*(-)\s|:\s*([|>](?:[+-][1-9]?|[1-9][+-]?)?)\s*(?:#.*)?$");
        result.keyword("key", r"(?:^|[-{,])\s*([\w.-]+(?:[ \t]+[\w.-]+)*)\s*:(?:\s|$)");
        result.keyword("boolean", r"(?i)\b(?:true|false)\b");
        result.keyword("digit", r"\b(?:0x[\da-fA-F]+|0o[0-7]+|\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)\b");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("key", r"^\s*[ \.a-zA-Z_-]+:");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        result.keyword("tag", "!!(?:bool|int|float|str|timestamp|null|binary)");
        add_keywords(&mut result, &["No", "Yes", "no", "yes", "true", "false", "null"]);
        result
    })
}

fn csv_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", "\"", "\"", false);
        result.keyword("keyword", ",");
        result
    })
}

fn shell_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        for delimiter in ["EOF", "EOT", "END"] {
            result.bounded(
                "string",
                &format!(r#"(<<-?\s*(?:{delimiter}|"{delimiter}"|'{delimiter}'))\s*$"#),
                &format!(r"^\t*{delimiter}$"),
                false,
            );
        }
        result.keyword("reference", r"\$(?:\{[^{}]+\}|[A-Za-z_]\w*|[0-9@*#?$!_-])");
        result.keyword("operator", r"<<<|<<-?|\|&|&>>?|;;|;&|;;&|\[\[|\]\]|\|");
        result.keyword("attribute", r"(?:^|\s)(--[A-Za-z][\w-]*|-[A-Za-z]+)\b");
        result.bounded("string", "`", "`", true);
        result.bounded_interp("string", "\"", "\"", "\\$\\(", "\\)", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("boolean", "\\b(true|false)\\b");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)", r"(\-=)", r"(\*=)",
            r"(\\=)", r"(\{)", r"(\})", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)", r"(\$)", r"(\.\.)",
            r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(\.)", r"(&)",
        ]);
        add_keywords(&mut result, &[
            "if", "then", "else", "elif", "fi", "case", "esac", "for", "while", "until", "do", "done",
            "in", "function", "select", "continue", "break", "return", "exit", "source", "declare", "readonly",
            "local", "export", "ls", "cd", "pwd", "cp", "mv", "rm", "mkdir", "rmdir", "touch", "chmod",
            "chown", "grep", "awk", "sed", "cat", "head", "tail", "sort", "uniq", "wc", "cut", "paste",
            "find", "tar", "gzip", "gunzip", "zip", "unzip", "ssh", "scp", "rsync", "curl", "wget", "ping",
            "traceroute", "netstat", "ps", "kill", "top", "df", "du", "date", "cal", "history", "alias",
            "source", "source", "exec", "exit", "help", "man", "info", "echo", "fgrep", "apropos", 
            "whoami", "python", "bg", "fg", "sleep", "jobs", "read", "trap", "clear", "sh", "bash",
        ]);
        bulk_add(&mut result, "function", &["\\b([a-z_][A-Za-z0-9_\\?!]*)\\s*\\("]);
        result
    })
}

fn sql_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", r"/\*", r"\*/", false);
        result.bounded("string", r"\$\$", r"\$\$", false);
        result.bounded("string", "`", "`", false);
        result.keyword("boolean", r"(?i)\b(?:true|false)\b");
        result.keyword("reference", r"\$[1-9]\d*|(?:^|[^:])(:[A-Za-z_]\w*)");
        result.keyword("operator", r"->>?|#>>?|::|<=|>=|<>|!=|\|\|?|\^");
        result.keyword("function", r"(?i)\b(count|sum|avg|min|max|coalesce|nullif|row_number|rank|dense_rank|lag|lead|cast|substring|concat)\s*\(");
        result.keyword("keyword", r"(?i)\b(?:with|recursive|returning|over|partition|window|offset|fetch|rows|range|filter|having|merge|using|conflict|materialized|lateral|intersect|except|cross|begin|commit|rollback|transaction|explain|integer|bigint|numeric|text|boolean|timestamp|jsonb)\b");
        result.keyword("comment", "(--.*)$");
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "\'", "\'", true);
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"\+", "-", r"\*", "/", "%", "=", "<>", "!=", "<", ">", "<=", ">=", "&", "|", "^",
            "~", "||", "=",
        ]);
        add_keywords_case_indep(&mut result, &[
            "ADD", "ALL", "ALTER", "AND", "AS", "ASC", "BETWEEN", "BY", "CASE", "CHECK",
            "COLUMN", "CONSTRAINT", "CREATE", "DATABASE", "DEFAULT", "DELETE", "DESC",
            "DISTINCT", "DROP", "ELSE", "END", "EXISTS", "FOREIGN", "FROM", "FULL", "GROUP",
            "HAVING", "IN", "INDEX", "INNER", "INSERT", "INTO", "IS", "JOIN", "LEFT", "LIKE",
            "LIMIT", "NOT", "NULL", "ON", "OR", "ORDER", "OUTER", "PRIMARY", "REFERENCES",
            "RIGHT", "SELECT", "SET", "TABLE", "TOP", "TRUNCATE", "UNION", "UNIQUE", "UPDATE",
            "VALUES", "VIEW", "WHERE", "SHOW", "USE", "VARCHAR"
        ]);
        result
    })
}

fn xml_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("comment", "<!--", "-->", false);
        result.bounded("string", r"<!\[CDATA\[", r"\]\]>", false);
        result.bounded("attribute", r"<\?", r"\?>", false);
        result.keyword("tag", r"</?[A-Za-z_][\w:.-]*|<![A-Z]+|/>|[<>]");
        result.keyword("attribute", r"([A-Za-z_:][\w:.-]*)\s*=");
        markup_attribute_strings(&mut result);
        result.keyword("reference", r"&(?:#[0-9]+|#x[\da-fA-F]+|[A-Za-z_:][\w:.-]*);");
        result.keyword("operator", "=");
        result
    })
}

fn markup_attribute_strings(h: &mut Highlighter) {
    h.bounded("string", r#"=\s*(")"#, "\"", false);
    h.bounded("string", r"=\s*(')", "'", false);
}

fn nushell_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded_interp("string", r#"\$""#, "\"", r"\(", r"\)", true);
        result.keyword("reference", r"\$[A-Za-z_]\w*(?:\.[\w-]+)*");
        result.keyword("boolean", r"\b(?:true|false)\b");
        result.keyword("digit", r"\b\d+(?:\.\d+)?(?:ns|us|ms|sec|min|hr|day|wk|[kKmMgGtT]i?[bB]|[bB])\b");
        result.keyword("operator", r"\.\.<|\.\.=|=~|!~|\+\+|\*\*");
        add_keywords(&mut result, &["const", "module", "extern", "hide", "overlay", "match", "loop", "while", "break", "continue", "return", "export-env", "let-env", "nothing"]);
        result.bounded("string", "\"", "\"", true);
        result.bounded("string", "'", "'", true);
        result.keyword("comment", "(#.*)$");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(%)", r"(\+=)",
            r"(\-=)", r"(\*=)", r"(\\=)", r"(\{)", r"(\})", r"(==)", r"(!=)", r"(>=)",
            r"(<=)", r"(<)", r"(>)", r"(\$)", r"(\.\.)", r"(<<)", r"(>>)", r"(\&\&)", 
            r"(\|\|)", r"(!)\S", r"(\.)", r"(&)", r"(\|)"
        ]);
        add_keywords(&mut result, &[
            "alias", "append", "build-string", "cd", "config", "cp", "debug", "def", "do",
            "each", "echo", "else", "empty?", "enter", "every", "exit", "export", "filter",
            "first", "flatten", "for", "format", "from", "get", "group-by", "help", "history",
            "if", "insert", "keep", "last", "let", "ls", "math", "merge", "metadata", "move",
            "mut", "open", "parse", "pivot", "plugin", "post", "pre", "prune", "reduce", "reject",
            "rename", "rm", "save", "select", "skip", "sort-by", "source", "split", "str", "table",
            "to", "touch", "uniq", "update", "url", "use", "where", "with-env", "drop", "complete",
            "load-env", "exec", "mkdir", "du", "glob", "mktemp", "mv", "ps", "run-external", "start",
            "sys", "uname", "watch", "which", "nu-check", "nu-highlight", "print", "decode", "char",
            "encode", "detect", "url", "dexit", "shells", "random", "gstat", "ansi", "input",
            "keybindings", "kill", "sleep", "term", "ulimit", "whoami", "is-terminal", "clear", "path",
            "http", "query", "port", "tutor", "math", "polars", "hash", "cal", "generate", "seq",
            "columns", "collect", "compact", "flatten", "group", "headers", "transpose", "enumerate",
            "catch", "try", "find", "upsert", "string", "pattern", "fill",
        ]);
        result
    })
}

fn tex_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.bounded("string", r"\$\$", r"\$\$", true);
        result.bounded("string", r"\\\[", r"\\\]", false);
        result.bounded("string", r"\\\(", r"\\\)", false);
        result.bounded("block", r"\\begin\{verbatim\*?\}", r"\\end\{verbatim\*?\}", false);
        result.keyword("keyword", r"\\(?:[A-Za-z@]+\*?|[%#$&_{}])");
        result.bounded("string", "\\$", "\\$", true);
        result.keyword("comment", r"[^\\](%.*)$");
        result.keyword("comment", r"^(%.*)$");
        result.keyword("digit", "\\b(\\d+\\.\\d+|\\d+)");
        bulk_add(&mut result, "operator", &[
            r"(=)", r"(\+)", r"(\-)", r"(\*)", r"(\s/\s)", r"\s(//)\s", r"(#)", r"(\+=)", r"(\-=)", 
            r"(\*=)", r"(\\=)", r"(\^)", r"(%)", r"(==)", r"(!=)", r"(>=)", r"(<=)", r"(<)", r"(>)",
            r"(\$)", r"(\.\.)", r"(<<)", r"(>>)", r"(\&\&)", r"(\|\|)", r"(!)\S", r"(&)", r"(\|)",
        ]);
        result
    })
}

fn diff_syntax_highlighter() -> &'static Highlighter {
    static HIGHLIGHTER: OnceLock<Highlighter> = OnceLock::new();
    HIGHLIGHTER.get_or_init(|| {
        let mut result = Highlighter::new(4);
        result.keyword("heading", r"^(?:diff --git |index |--- |\+\+\+ |(?:new|deleted) file mode |(?:old|new) mode |(?:rename|copy) (?:from|to) ).*$");
        result.keyword("comment", r"^\\ No newline at end of file$");
        result.keyword("insertion", r"^(\+(?:[^+]|$).*)$");
        result.keyword("deletion", r"^\-(?:[^-]|$).*$");
        result.keyword("comment", r"@@.*@@");
        result
    })
}

fn double_quoted(h: &mut Highlighter) {
    h.bounded("string", "\"", "\"", true);
}

fn c_comments(h: &mut Highlighter) {
    h.bounded("comment", r"/\*", r"\*/", false);
    h.keyword("comment", r"//.*$");
}

fn calls(h: &mut Highlighter) {
    h.keyword("function", r"\b([A-Za-z_]\w*)\s*\(");
}

fn powershell() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", "<#", "#>", false);
    h.keyword("comment", r"#.*$");
    h.bounded("string", r#"@"\s*$"#, r#"^"@"#, false);
    h.bounded("string", r"@'\s*$", r"^'@", false);
    double_quoted(&mut h);
    h.bounded("string", "'", "'", false);
    h.keyword("boolean", r"(?i)\$(?:true|false)\b");
    h.keyword("keyword", r"(?i)\$null\b");
    h.keyword("reference", r"\$(?:\{[^}]+\}|[A-Za-z_]\w*(?::\w+)?|[?$^_])");
    h.keyword("struct", r"\[([A-Za-z_][\w.]*)\]");
    h.keyword("operator", r"(?i)-(?:[ci]?(?:eq|ne|lt|le|gt|ge|like|notlike|match|notmatch|contains|notcontains|in|notin|replace|split)|join|and|or|xor|not|is|isnot|as)\b|\?\??=?|\|");
    h.keyword("attribute", r"(?:^|\s)(-[A-Za-z][\w-]*)");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f]+|0b[01]+|\d+(?:\.\d+)?(?:e[+-]?\d+)?)(?:kb|mb|gb|tb|pb)?\b",
    );
    add_keywords_case_indep(
        &mut h,
        &[
            "begin",
            "break",
            "catch",
            "class",
            "continue",
            "data",
            "do",
            "dynamicparam",
            "else",
            "elseif",
            "end",
            "enum",
            "exit",
            "filter",
            "finally",
            "for",
            "foreach",
            "function",
            "if",
            "in",
            "param",
            "process",
            "return",
            "switch",
            "throw",
            "trap",
            "try",
            "until",
            "using",
            "while",
        ],
    );
    h.keyword("function", r"\b[A-Za-z]+-[A-Za-z][\w-]*\b");
    h
}

fn fsharp() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", r"\(\*", r"\*\)", false);
    h.keyword("comment", r"//.*$");
    h.bounded("attribute", r"\[<", r">\]", false);
    h.bounded("string", "\"\"\"", "\"\"\"", false);
    h.bounded_interp("string", r#"\$""#, "\"", r"\{", r"\}", true);
    double_quoted(&mut h);
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("reference", r"'\p{L}\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f_]+|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:uy|us|ul|un|u|y|s|l|n|f|m)?\b");
    add_keywords(
        &mut h,
        &[
            "abstract",
            "and",
            "as",
            "assert",
            "base",
            "class",
            "default",
            "delegate",
            "do",
            "done",
            "downcast",
            "downto",
            "elif",
            "else",
            "end",
            "exception",
            "extern",
            "finally",
            "for",
            "fun",
            "function",
            "if",
            "in",
            "inherit",
            "inline",
            "interface",
            "internal",
            "lazy",
            "let",
            "match",
            "member",
            "module",
            "mutable",
            "namespace",
            "new",
            "null",
            "of",
            "open",
            "override",
            "private",
            "public",
            "rec",
            "return",
            "static",
            "struct",
            "then",
            "to",
            "try",
            "type",
            "upcast",
            "use",
            "val",
            "when",
            "while",
            "with",
            "yield",
        ],
    );
    h.keyword(
        "operator",
        r"\|>+|<+\||>>|<<|->|<-|::|<>|&&|\|\||[=+*/%@^<>|-]",
    );
    h.keyword("struct", r"\b(?:type|exception)\s+([A-Za-z_]\w*)");
    h.keyword(
        "function",
        r"\blet(?:\s+rec|\s+inline)?\s+([a-z_]\w*)\s+(?:[a-z_]|\()",
    );
    h
}

fn ocaml() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", r"\(\*", r"\*\)", false);
    h.bounded("string", r"\{\|", r"\|\}", false);
    double_quoted(&mut h);
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("reference", r"'\p{L}\w*");
    h.keyword("attribute", r"\[@{1,3}[A-Za-z_][\w.]*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)[ln]?\b",
    );
    add_keywords(
        &mut h,
        &[
            "and",
            "as",
            "assert",
            "begin",
            "class",
            "constraint",
            "do",
            "done",
            "downto",
            "effect",
            "else",
            "end",
            "exception",
            "external",
            "for",
            "fun",
            "function",
            "functor",
            "if",
            "in",
            "include",
            "inherit",
            "initializer",
            "lazy",
            "let",
            "match",
            "method",
            "module",
            "mutable",
            "new",
            "nonrec",
            "object",
            "of",
            "open",
            "private",
            "rec",
            "sig",
            "struct",
            "then",
            "to",
            "try",
            "type",
            "val",
            "virtual",
            "when",
            "while",
            "with",
        ],
    );
    h.keyword("operator", r"->|<-|::|:=|;;|\|>|@@|[+*/-]\.|[=+*/@^<>|-]");
    h.keyword("struct", r"\b[A-Z]\w*");
    h.keyword(
        "function",
        r"\blet(?:\s+rec)?\s+([a-z_]\w*)\s+(?:[a-z_~?]|\()",
    );
    h
}

fn elixir() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    h.bounded_interp("string", "\"\"\"", "\"\"\"", r"#\{", r"\}", true);
    h.bounded_interp("string", "\"", "\"", r"#\{", r"\}", true);
    h.bounded_interp("string", "'", "'", r"#\{", r"\}", true);
    h.keyword(
        "string",
        r"~[A-Za-z]/(?:\\.|[^/\\])*/[a-z]*|:[A-Za-z_]\w*[!?]?",
    );
    h.keyword("attribute", r"@[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f_]+|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "after",
            "alias",
            "and",
            "case",
            "catch",
            "cond",
            "def",
            "defdelegate",
            "defexception",
            "defguard",
            "defimpl",
            "defmacro",
            "defmodule",
            "defp",
            "defprotocol",
            "defstruct",
            "do",
            "else",
            "end",
            "fn",
            "for",
            "if",
            "import",
            "in",
            "nil",
            "not",
            "or",
            "quote",
            "raise",
            "receive",
            "require",
            "rescue",
            "try",
            "unless",
            "unquote",
            "use",
            "when",
            "with",
        ],
    );
    h.keyword(
        "operator",
        r"\|>|<-|->|=>|\\\\|===|!==|==|!=|<=|>=|<>|\+\+|--|&&|\|\||[=+*/<>|&!-]",
    );
    h.keyword("struct", r"\b[A-Z]\w*(?:\.[A-Z]\w*)*");
    h.keyword("function", r"\b(?:def|defp|defmacro)\s+([a-z_]\w*[!?]?)");
    calls(&mut h);
    h
}

fn clojure() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r";.*$");
    h.bounded("string", r##"#""##, "\"", true);
    double_quoted(&mut h);
    h.keyword(
        "character",
        r"\\(?:newline|space|tab|return|backspace|formfeed|u[\da-fA-F]{4}|o[0-7]{1,3}|.)",
    );
    h.keyword("attribute", r"::?[\w*+!?.<>=$%&/-]+");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?:^|[\s(\[{,])([+-]?(?:0[xX][\da-fA-F]+|\d+[rR][\da-zA-Z]+|\d+/\d+|\d+(?:\.\d+)?(?:[eE][+-]?\d+)?[NM]?))\b");
    add_keywords(
        &mut h,
        &[
            "def",
            "defn",
            "defmacro",
            "defmulti",
            "defmethod",
            "defprotocol",
            "defrecord",
            "deftype",
            "do",
            "fn",
            "if",
            "let",
            "loop",
            "recur",
            "quote",
            "var",
            "throw",
            "try",
            "catch",
            "finally",
            "new",
            "set!",
            "ns",
            "in-ns",
            "require",
            "import",
            "nil",
            "when",
            "cond",
            "case",
            "for",
            "doseq",
        ],
    );
    h.keyword("operator", r"#[_?'{(]|~@?|[\x60'@^]");
    h.keyword("function", r"\(\s*([A-Za-z_*+!?<>=-][\w*+!?.<>=$%&/-]*)");
    h
}

fn julia() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", "#=", "=#", false);
    h.keyword("comment", r"#.*$");
    h.bounded_interp("string", "\"\"\"", "\"\"\"", r"\$\(", r"\)", true);
    h.bounded_interp("string", "\"", "\"", r"\$\(", r"\)", true);
    h.bounded("string", "\x60", "\x60", true);
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("macro", r"@[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f_]+(?:\.[\da-f_]+)?(?:p[+-]?[\d_]+)?|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:[ef][+-]?[\d_]+)?)\b");
    add_keywords(
        &mut h,
        &[
            "abstract",
            "baremodule",
            "begin",
            "break",
            "catch",
            "const",
            "continue",
            "do",
            "else",
            "elseif",
            "end",
            "export",
            "finally",
            "for",
            "function",
            "global",
            "if",
            "import",
            "in",
            "let",
            "local",
            "macro",
            "module",
            "mutable",
            "primitive",
            "public",
            "quote",
            "return",
            "struct",
            "try",
            "type",
            "using",
            "where",
            "while",
            "nothing",
            "missing",
        ],
    );
    h.keyword(
        "operator",
        r"\.\.\.|::|<:|>:|=>|->|[=!<>]=|&&|\|\||\.?[=+*/^%<>-]|[∈∉≤≥≠÷]",
    );
    h.keyword("struct", r"\b(?:struct|type)\s+(\p{L}\w*)");
    h.keyword("function", r"\b(\p{L}\w*!?)\s*\(");
    h
}

fn zig() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"//.*$");
    h.keyword("string", r"\\\\.*$");
    double_quoted(&mut h);
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("macro", r"@[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f_]+(?:\.[\da-f_]+)?(?:p[+-]?[\d_]+)?|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)\b");
    add_keywords(
        &mut h,
        &[
            "addrspace",
            "align",
            "allowzero",
            "and",
            "anyframe",
            "anytype",
            "asm",
            "break",
            "callconv",
            "catch",
            "comptime",
            "const",
            "continue",
            "defer",
            "else",
            "enum",
            "errdefer",
            "error",
            "export",
            "extern",
            "fn",
            "for",
            "if",
            "inline",
            "noalias",
            "noinline",
            "nosuspend",
            "opaque",
            "or",
            "packed",
            "pub",
            "resume",
            "return",
            "struct",
            "suspend",
            "switch",
            "test",
            "threadlocal",
            "try",
            "union",
            "unreachable",
            "var",
            "volatile",
            "while",
            "null",
            "undefined",
            "void",
            "bool",
            "isize",
            "usize",
            "noreturn",
            "type",
            "[iu][0-9]+",
            "f(?:16|32|64|80|128)",
        ],
    );
    h.keyword(
        "operator",
        r"\.\.\.?|=>|\.\?|\.\*|\|\|=?|<<[|=]?|>>=?|[+*-][%|]?=?|[=!<>]=|[/?&|^=<>]",
    );
    calls(&mut h);
    h
}

fn groovy() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    h.bounded_interp("string", "\"\"\"", "\"\"\"", r"\$\{", r"\}", true);
    h.bounded("string", "'''", "'''", true);
    h.bounded_interp("string", r"\$/", r"/\$", r"\$\{", r"\}", false);
    h.bounded_interp("string", "\"", "\"", r"\$\{", r"\}", true);
    h.bounded("string", "'", "'", true);
    h.keyword("attribute", r"@[A-Za-z_][\w.]*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)[gilfd]?\b",
    );
    add_keywords(
        &mut h,
        &[
            "abstract",
            "as",
            "assert",
            "break",
            "case",
            "catch",
            "class",
            "const",
            "continue",
            "def",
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
            "in",
            "instanceof",
            "interface",
            "new",
            "null",
            "package",
            "private",
            "protected",
            "public",
            "record",
            "return",
            "static",
            "super",
            "switch",
            "this",
            "throw",
            "throws",
            "trait",
            "try",
            "var",
            "void",
            "while",
        ],
    );
    h.keyword(
        "operator",
        r"\?\.|\?:|\?=|\*\.|\.&|::|->|<=>|==~|=~|\.\.<|\.\.|[=!<>]=|&&|\|\||[=+*/%<>-]",
    );
    h.keyword(
        "struct",
        r"\b(?:class|interface|trait|enum|record)\s+([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn objective_c() -> Highlighter {
    let mut h = cpp_syntax_highlighter().clone();
    h.bounded("string", r#"@""#, "\"", true);
    h.keyword("boolean", r"\b(?:YES|NO)\b");
    h.keyword("keyword", r"@(?:interface|implementation|protocol|end|class|selector|property|synthesize|dynamic|autoreleasepool|try|catch|finally|throw|optional|required|public|protected|private|package|encode|synchronized|import|available)\b");
    add_keywords(&mut h, &["id", "instancetype", "nil", "Nil", "SEL", "BOOL"]);
    h.keyword("operator", r"(@)[\[{]");
    h.keyword("header", r#"^\s*#\s*import\s*(<[^>]+>|"[^"]+")"#);
    h
}

fn solidity() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    h.bounded("string", r#"(?:\b(?:hex|unicode))?""#, "\"", true);
    h.bounded("string", r"(?:\b(?:hex|unicode))?'", "'", true);
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "abstract",
            "address",
            "anonymous",
            "assembly",
            "bool",
            "break",
            "bytes[0-9]*",
            "calldata",
            "catch",
            "constant",
            "constructor",
            "continue",
            "contract",
            "delete",
            "do",
            "else",
            "emit",
            "enum",
            "error",
            "event",
            "external",
            "fallback",
            "for",
            "function",
            "if",
            "immutable",
            "import",
            "indexed",
            "interface",
            "internal",
            "is",
            "library",
            "mapping",
            "memory",
            "modifier",
            "new",
            "override",
            "payable",
            "pragma",
            "private",
            "public",
            "pure",
            "receive",
            "return",
            "returns",
            "revert",
            "storage",
            "string",
            "struct",
            "try",
            "type",
            "u?int[0-9]*",
            "unchecked",
            "using",
            "view",
            "virtual",
            "while",
            "wei",
            "gwei",
            "ether",
            "seconds",
            "minutes",
            "hours",
            "days",
            "weeks",
        ],
    );
    h.keyword(
        "operator",
        r"=>|->|\*\*|<<=?|>>=?|&&|\|\||[=!<>]=|\+\+|--|[+*/%&|^~-]=?|[=<>?:!]",
    );
    h.keyword(
        "struct",
        r"\b(?:contract|interface|library|struct|enum)\s+([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn graphql() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    h.bounded("string", "\"\"\"", "\"\"\"", true);
    double_quoted(&mut h);
    h.keyword("reference", r"\$[A-Za-z_]\w*");
    h.keyword("attribute", r"@[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?");
    add_keywords(
        &mut h,
        &[
            "directive",
            "enum",
            "extend",
            "fragment",
            "implements",
            "input",
            "interface",
            "mutation",
            "null",
            "on",
            "query",
            "repeatable",
            "scalar",
            "schema",
            "subscription",
            "type",
            "union",
            "Int",
            "Float",
            "String",
            "Boolean",
            "ID",
        ],
    );
    h.keyword(
        "struct",
        r"\b(?:type|enum|interface|input|scalar|union)\s+([A-Za-z_]\w*)",
    );
    h.keyword(
        "function",
        r"\b(?:query|mutation|subscription|fragment)\s+([A-Za-z_]\w*)",
    );
    h.keyword("operator", r"\.\.\.|[!&=|:{}\[\]()]");
    h
}

fn hcl() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    h.keyword("comment", r"#.*$");
    h.bounded_interp("string", "\"", "\"", r"[$%]\{", r"\}", true);
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b");
    add_keywords(
        &mut h,
        &[
            "check",
            "data",
            "dynamic",
            "for",
            "if",
            "in",
            "locals",
            "module",
            "moved",
            "null",
            "output",
            "provider",
            "resource",
            "terraform",
            "variable",
            "import",
            "removed",
        ],
    );
    h.keyword("key", r"\b([A-Za-z_][\w-]*)\s*=[^=]");
    h.keyword(
        "reference",
        r"\b(?:var|local|module|data|each|count|path|self)\.[\w.-]+",
    );
    h.keyword("operator", r"=>|\.\.\.|[=!<>]=|&&|\|\||[=+*/%<>?:!-]");
    calls(&mut h);
    h
}

fn dockerfile() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("attribute", r"(?i)^\s*#\s*(?:syntax|escape|check)\s*=.*$");
    h.keyword("comment", r"^\s*#.*$");
    h.keyword("keyword", r"(?i)^\s*(add|arg|cmd|copy|entrypoint|env|expose|from|healthcheck|label|maintainer|onbuild|run|shell|stopsignal|user|volume|workdir)\b");
    h.keyword("keyword", r"(?i)^\s*from\s+[^ \t]+\s+(as)\b");
    h.keyword("attribute", r"\s(--[a-z][\w-]*)(?:=|\s|$)");
    h.keyword("reference", r"\$(?:\{[^}]+\}|[A-Za-z_]\w*)");
    double_quoted(&mut h);
    h.bounded("string", "'", "'", false);
    h.keyword("operator", r"&&|\|\||[=<>|]|\x5c$");
    h
}

fn makefile() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    h.keyword("reference", r"\$\([^()]+\)|\$\{[^{}]+\}|\$[@%<?^+*|]");
    h.keyword("attribute", r"^\.[A-Z_]+:");
    h.keyword("function", r"^([^ \t#:=][^#:=]*?)\s*::?(?:\s|$)");
    h.keyword("keyword", r"^\s*(?:define|endef|ifdef|ifndef|ifeq|ifneq|else|endif|include|sinclude|-include|override|export|unexport|private|vpath|undefine)\b");
    h.keyword("operator", r":::=|::=|:=|\?=|\+=|!=|=|::?");
    double_quoted(&mut h);
    h.bounded("string", "'", "'", false);
    h
}

fn fortran() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("attribute", r"(?i)^\s*!\$(?:omp|acc)\b.*$");
    h.keyword("comment", r"!.*$");
    double_quoted(&mut h);
    h.bounded("string", "'", "'", false);
    h.keyword("boolean", r"(?i)\.(?:true|false)\.(?:_[\w]+)?");
    h.keyword(
        "digit",
        r#"(?i)\b[boz](?:'[0-9a-f]+'|"[0-9a-f]+")|\b\d+(?:\.\d*)?(?:[edq][+-]?\d+)?(?:_\w+)?"#,
    );
    h.keyword(
        "operator",
        r"(?i)\.(?:and|or|not|eqv|neqv|eq|ne|lt|le|gt|ge)\.|::|=>|\*\*|//|[<>=]/?=|[+*/=<>%-]",
    );
    add_keywords_case_indep(
        &mut h,
        &[
            "allocate",
            "associate",
            "block",
            "call",
            "case",
            "character",
            "class",
            "complex",
            "contains",
            "continue",
            "cycle",
            "deallocate",
            "dimension",
            "do",
            "double",
            "elemental",
            "else",
            "elseif",
            "end",
            "enddo",
            "endif",
            "endmodule",
            "exit",
            "function",
            "if",
            "implicit",
            "import",
            "integer",
            "intent",
            "interface",
            "logical",
            "module",
            "none",
            "nullify",
            "only",
            "parameter",
            "pointer",
            "print",
            "private",
            "procedure",
            "program",
            "public",
            "pure",
            "read",
            "real",
            "recursive",
            "result",
            "return",
            "select",
            "stop",
            "subroutine",
            "then",
            "type",
            "use",
            "where",
            "write",
        ],
    );
    h.keyword(
        "function",
        r"(?i)\b(?:call|function|subroutine)\s+([a-z]\w*)",
    );
    calls(&mut h);
    h
}

fn erlang() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"%.*$");
    h.keyword("attribute", r"^\s*(-(?:behaviou?r|callback|compile|define|export(?:_type)?|ifn?def|include(?:_lib)?|module|on_load|opaque|record|spec|type|undef))\b");
    h.keyword(
        "character",
        r"\$(?:\\(?:x\{[\da-fA-F]+\}|x[\da-fA-F]{2}|.)|.)",
    );
    double_quoted(&mut h);
    h.bounded("string", "'", "'", true);
    h.keyword("macro", r"\?\??[A-Za-z_]\w*");
    h.keyword("reference", r"#(?:[a-z]\w*)");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"\b(?:[0-9][\d_]*#[\da-zA-Z_]+|[0-9][\d_]*(?:\.[\d_]+(?:[eE][+-]?[\d_]+)?)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "after", "and", "andalso", "band", "begin", "bnot", "bor", "bsl", "bsr", "bxor",
            "case", "catch", "cond", "div", "else", "end", "fun", "if", "let", "maybe", "not",
            "of", "or", "orelse", "receive", "rem", "try", "when", "xor",
        ],
    );
    h.keyword(
        "operator",
        r"=:=|=/=|==|/=|=<|>=|\?=|:=|=>|->|<-|<<|>>|\|\||\+\+|--|[+*/<>=!-]",
    );
    h.keyword("namespace", r"\b([a-z]\w*):[a-z]\w*");
    h.keyword("reference", r"\b[A-Z_]\w*\b");
    calls(&mut h);
    h
}

fn nim() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", r"#\[", r"\]#", false);
    h.keyword("comment", r"#.*$");
    h.bounded("attribute", r"\{\.", r"\.\}", false);
    h.bounded("string", "\"\"\"", "\"\"\"", false);
    double_quoted(&mut h);
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:'[ifud]\d+)?\b");
    add_keywords(
        &mut h,
        &[
            "addr",
            "and",
            "as",
            "asm",
            "bind",
            "block",
            "break",
            "case",
            "cast",
            "concept",
            "const",
            "continue",
            "converter",
            "defer",
            "discard",
            "distinct",
            "div",
            "do",
            "elif",
            "else",
            "end",
            "enum",
            "except",
            "export",
            "finally",
            "for",
            "from",
            "func",
            "if",
            "import",
            "in",
            "include",
            "interface",
            "is",
            "iterator",
            "let",
            "macro",
            "method",
            "mixin",
            "mod",
            "nil",
            "not",
            "object",
            "of",
            "or",
            "out",
            "proc",
            "ptr",
            "raise",
            "ref",
            "return",
            "shl",
            "shr",
            "static",
            "template",
            "try",
            "tuple",
            "type",
            "using",
            "var",
            "when",
            "while",
            "xor",
            "yield",
        ],
    );
    h.keyword("operator", r"\.\.<|\.\.|[=!<>]=|[+*/-]=?|[=<>@&|^]");
    h.keyword(
        "function",
        r"\b(?:proc|func|method|template|macro|iterator|converter)\s+([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn crystal() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("attribute", r"@\[[A-Za-z_]", r"\]", false);
    h.bounded_interp("string", "\"", "\"", r"#\{", r"\}", true);
    h.keyword("comment", r"#.*$");
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("string", r":(?:[A-Za-z_]\w*[!?]?)");
    h.keyword("reference", r"@@?[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:_?[iuf](?:8|16|32|64|128))?\b");
    add_keywords(
        &mut h,
        &[
            "abstract",
            "alias",
            "annotation",
            "as",
            "asm",
            "begin",
            "break",
            "case",
            "class",
            "def",
            "do",
            "else",
            "elsif",
            "end",
            "ensure",
            "enum",
            "extend",
            "for",
            "fun",
            "if",
            "in",
            "include",
            "instance_sizeof",
            "lib",
            "macro",
            "module",
            "next",
            "nil",
            "of",
            "out",
            "pointerof",
            "private",
            "protected",
            "require",
            "rescue",
            "return",
            "select",
            "self",
            "sizeof",
            "struct",
            "super",
            "then",
            "type",
            "typeof",
            "union",
            "unless",
            "until",
            "verbatim",
            "when",
            "while",
            "with",
            "yield",
        ],
    );
    h.keyword("macro", r"\{\{|\}\}|\{%|%\}");
    h.keyword("operator", r"\.\.\.?|&\.|<=>|[=!<>]=|&&|\|\||[+*/%&|<>=-]");
    h.keyword("struct", r"\b[A-Z]\w*(?:::[A-Z]\w*)*");
    h.keyword("function", r"\b(?:def|fun|macro)\s+([a-z_]\w*[!?]?)");
    calls(&mut h);
    h
}

fn d() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    h.bounded("comment", r"/\+", r"\+/", false);
    h.bounded("string", r#"\br""#, "\"", false);
    h.bounded("string", "\x60", "\x60", false);
    double_quoted(&mut h);
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("attribute", r"@[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f_]+(?:\.[\da-f_]+)?(?:p[+-]?[\d_]+)?|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:ul?|lu?|f|i)?\b");
    add_keywords(
        &mut h,
        &[
            "abstract",
            "alias",
            "align",
            "asm",
            "assert",
            "auto",
            "body",
            "bool",
            "break",
            "case",
            "cast",
            "catch",
            "class",
            "const",
            "continue",
            "debug",
            "default",
            "delegate",
            "delete",
            "deprecated",
            "do",
            "else",
            "enum",
            "export",
            "extern",
            "final",
            "finally",
            "for",
            "foreach",
            "foreach_reverse",
            "function",
            "goto",
            "if",
            "immutable",
            "import",
            "in",
            "inout",
            "interface",
            "invariant",
            "is",
            "lazy",
            "mixin",
            "module",
            "new",
            "nothrow",
            "null",
            "out",
            "override",
            "package",
            "pragma",
            "private",
            "protected",
            "public",
            "pure",
            "ref",
            "return",
            "scope",
            "shared",
            "static",
            "struct",
            "super",
            "switch",
            "synchronized",
            "template",
            "this",
            "throw",
            "try",
            "typeof",
            "union",
            "unittest",
            "version",
            "void",
            "while",
            "with",
            "__traits",
        ],
    );
    h.keyword(
        "operator",
        r"=>|\.\.\.?|\^\^=?|~=?|>>>=?|<<=?|\+\+|--|[=!<>]=|&&|\|\||[=+*/%<>!-]",
    );
    h.keyword(
        "struct",
        r"\b(?:class|interface|struct|union|enum)\s+([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn verilog() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    double_quoted(&mut h);
    h.keyword("macro", r"\x60[A-Za-z_]\w*");
    h.keyword("function", r"\$[A-Za-z_]\w*");
    h.keyword("digit", r"(?i)\b\d[\d_]*\s*'s?[bodh][\da-fxz?_]+|'(?:s?[bodh][\da-fxz?_]+|[01xz])|\b\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?(?:fs|ps|ns|us|ms|s)?\b");
    add_keywords(
        &mut h,
        &[
            "always",
            "always_comb",
            "always_ff",
            "always_latch",
            "assign",
            "automatic",
            "begin",
            "bit",
            "case",
            "casex",
            "casez",
            "class",
            "clocking",
            "const",
            "default",
            "disable",
            "else",
            "end",
            "endcase",
            "endclass",
            "endfunction",
            "endgenerate",
            "endinterface",
            "endmodule",
            "endpackage",
            "endtask",
            "enum",
            "event",
            "for",
            "foreach",
            "forever",
            "fork",
            "function",
            "generate",
            "genvar",
            "if",
            "initial",
            "inout",
            "input",
            "int",
            "interface",
            "join",
            "localparam",
            "logic",
            "module",
            "negedge",
            "output",
            "package",
            "parameter",
            "posedge",
            "property",
            "reg",
            "repeat",
            "return",
            "signed",
            "struct",
            "task",
            "time",
            "typedef",
            "union",
            "unsigned",
            "wait",
            "while",
            "wire",
        ],
    );
    h.keyword(
        "operator",
        r"\|[-=]>|<<<|>>>|<<|>>|===|!==|[=!<>]=|&&|\|\||\+\+|--|::|[=+*/%<>~&|^!#@-]",
    );
    h.keyword(
        "struct",
        r"\b(?:module|interface|package|class)\s+([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn vlang() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    h.bounded("attribute", r"@\[[A-Za-z_]", r"\]", false);
    h.bounded_interp("string", "\"", "\"", r"\$\{", r"\}", true);
    h.bounded_interp("string", "'", "'", r"\$\{", r"\}", true);
    h.keyword("character", r"\x60(?:[^\x60\\]|\\.)\x60");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f_]+|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "as",
            "asm",
            "assert",
            "atomic",
            "break",
            "const",
            "continue",
            "defer",
            "dump",
            "else",
            "enum",
            "fn",
            "for",
            "go",
            "goto",
            "if",
            "import",
            "in",
            "interface",
            "is",
            "lock",
            "match",
            "module",
            "mut",
            "none",
            "or",
            "pub",
            "return",
            "rlock",
            "select",
            "shared",
            "sizeof",
            "spawn",
            "static",
            "struct",
            "type",
            "typeof",
            "union",
            "unsafe",
            "volatile",
        ],
    );
    h.keyword(
        "operator",
        r":=|<-|\.\.\.?|[=!<>]=|&&|\|\||\+\+|--|[=+*/%<>?!-]",
    );
    h.keyword(
        "struct",
        r"\b(?:struct|interface|enum|union|type)\s+([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn tcl() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"(?:^|;)\s*(#.*)$");
    double_quoted(&mut h);
    h.keyword("reference", r"\$(?:\{[^}]+\}|(?:\w+::)*\w+(?:\([^)]*\))?)");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f]+|0o[0-7]+|0b[01]+|\d+(?:\.\d+)?(?:e[+-]?\d+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "after",
            "append",
            "apply",
            "array",
            "break",
            "catch",
            "continue",
            "coroutine",
            "dict",
            "else",
            "elseif",
            "error",
            "eval",
            "expr",
            "for",
            "foreach",
            "global",
            "if",
            "incr",
            "interp",
            "lappend",
            "lassign",
            "lindex",
            "list",
            "lmap",
            "namespace",
            "package",
            "proc",
            "puts",
            "rename",
            "return",
            "set",
            "source",
            "switch",
            "tailcall",
            "throw",
            "try",
            "unset",
            "uplevel",
            "upvar",
            "variable",
            "while",
            "yield",
        ],
    );
    h.keyword("function", r"\bproc\s+((?:::)?[\w:]+)");
    h.keyword("operator", r"[{}\[\];]|[=!<>]=|&&|\|\|");
    h
}

fn lisp_literals(h: &mut Highlighter) {
    h.bounded("comment", r"#\|", r"\|#", false);
    h.keyword("comment", r";.*$");
    double_quoted(h);
    h.keyword("character", r"#\\(?:[A-Za-z][\w-]*|.)");
    h.keyword("attribute", r":[A-Za-z*+!_][\w*+!?/-]*");
    h.keyword(
        "digit",
        r"(?i)#(?:b[+-]?[01]+|o[+-]?[0-7]+|x[+-]?[\da-f]+)\b",
    );
    h.keyword(
        "digit",
        r"(?:^|[\s(])([+-]?\d+(?:/\d+|\.\d*)?(?:[eEdDfFlLsS][+-]?\d+)?)\b",
    );
    h.keyword("operator", r"#'|,@|['\x60,]");
}

fn common_lisp() -> Highlighter {
    let mut h = Highlighter::new(4);
    lisp_literals(&mut h);
    h.keyword("boolean", r"(?i)(?:^|[\s(])(t|nil)\b");
    h.keyword("keyword", r"(?i)\(\s*(let\*)(?:\s|\()");
    add_keywords_case_indep(
        &mut h,
        &[
            "and",
            "block",
            "case",
            "catch",
            "cond",
            "declare",
            "defclass",
            "defconstant",
            "defgeneric",
            "defmacro",
            "defmethod",
            "defpackage",
            "defparameter",
            "defstruct",
            "defun",
            "defvar",
            "do",
            "dolist",
            "dotimes",
            "eval-when",
            "flet",
            "function",
            "go",
            "handler-case",
            "if",
            "in-package",
            "labels",
            "lambda",
            "let",
            "loop",
            "macrolet",
            "multiple-value-bind",
            "or",
            "progn",
            "quote",
            "return-from",
            "setq",
            "symbol-macrolet",
            "tagbody",
            "throw",
            "unless",
            "unwind-protect",
            "when",
            "with-open-file",
        ],
    );
    h.keyword(
        "function",
        r"(?i)\(\s*def(?:un|macro|generic|method)\s+([^\s()]+)",
    );
    h.keyword("function", r"\(\s*([A-Za-z_+*/<>=!?-][\w+*/<>=!?-]*)");
    h
}

fn scheme() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword(
        "attribute",
        r"^#(?:lang|reader)\s+.+$|#!(?:fold-case|no-fold-case)\b",
    );
    h.keyword("boolean", r"(?i)#(?:true|false|t|f)\b");
    lisp_literals(&mut h);
    h.keyword("keyword", r"\(\s*(module\+|set!)(?:\s|\()");
    add_keywords(
        &mut h,
        &[
            "and",
            "begin",
            "case",
            "case-lambda",
            "cond",
            "cond-expand",
            "define",
            "define-library",
            "define-record-type",
            "define-syntax",
            "define-values",
            "delay",
            "do",
            "else",
            "export",
            "guard",
            "if",
            "import",
            "include",
            "lambda",
            "let",
            "letrec",
            "let-values",
            "match",
            "module",
            "or",
            "parameterize",
            "provide",
            "quasiquote",
            "quote",
            "require",
            "syntax-case",
            "syntax-rules",
            "unless",
            "when",
        ],
    );
    h.keyword("function", r"\(\s*define\s+\(\s*([^\s()]+)");
    h.keyword("function", r"\(\s*([A-Za-z_+*/<>=!?-][\w+*/<>=!?-]*)");
    h
}

fn cmake() -> Highlighter {
    let mut h = Highlighter::new(4);
    for equals in ["", "=", "==", "==="] {
        h.bounded(
            "comment",
            &format!(r"#\[{equals}\["),
            &format!(r"\]{equals}\]"),
            false,
        );
        h.bounded(
            "string",
            &format!(r"\[{equals}\["),
            &format!(r"\]{equals}\]"),
            false,
        );
    }
    h.bounded_interp("string", "\"", "\"", r"\$(?:ENV|CACHE)?\{", r"\}", true);
    h.keyword("comment", r"#.*$");
    h.keyword("reference", r"\$(?:(?:ENV|CACHE)?\{[^}]+\}|<[^>]+>)");
    h.keyword("boolean", r"(?i)\b(?:on|off|true|false|yes|no)\b");
    h.keyword("digit", r"\b\d+(?:\.\d+)*\b");
    add_keywords_case_indep(
        &mut h,
        &[
            "and",
            "block",
            "break",
            "continue",
            "else",
            "elseif",
            "endblock",
            "endforeach",
            "endfunction",
            "endif",
            "endmacro",
            "endwhile",
            "foreach",
            "function",
            "if",
            "macro",
            "not",
            "or",
            "return",
            "while",
        ],
    );
    h.keyword(
        "function",
        r"(?i)\b(?:function|macro)\s*\(\s*([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn fish() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"(?:^|[\s;|&])(#[^\r\n]*)");
    h.bounded_interp("string", "\"", "\"", r"\$\(", r"\)", true);
    h.bounded("string", "'", "'", true);
    h.keyword("reference", r"\$+[A-Za-z_]\w*");
    h.keyword("attribute", r"(?:^|\s)(--?[A-Za-z][\w-]*)");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("operator", r"&>>?|[12]>&[12]|>>|&&|\|\||[;|<>&]");
    add_keywords(
        &mut h,
        &[
            "abbr", "and", "argparse", "begin", "break", "builtin", "case", "command", "complete",
            "continue", "else", "end", "eval", "exec", "exit", "for", "function", "if", "in",
            "not", "or", "read", "return", "set", "source", "status", "switch", "test", "time",
            "while",
        ],
    );
    h.keyword("function", r"\bfunction\s+([A-Za-z_][\w-]*)");
    h
}

fn zsh() -> Highlighter {
    let mut h = shell_syntax_highlighter().clone();
    add_keywords(
        &mut h,
        &[
            "alias",
            "autoload",
            "bindkey",
            "compadd",
            "compdef",
            "emulate",
            "noglob",
            "setopt",
            "typeset",
            "unfunction",
            "unsetopt",
            "vared",
            "zcompile",
            "zle",
            "zmodload",
            "zparseopts",
        ],
    );
    h.keyword("attribute", r"\(#[a-z]+\d*\)");
    h
}

fn sass_rules(h: &mut Highlighter) {
    h.keyword("comment", r"//.*$");
    h.keyword("reference", r"\$[A-Za-z_-][\w-]*");
    h.keyword("keyword", r"(?i)@(?:use|forward|mixin|include|extend|function|return|if|else|for|each|while|at-root|debug|warn|error)\b");
    h.keyword("attribute", r"%[A-Za-z_-][\w-]*");
    h.keyword("operator", r"#\{|[=!<>]=");
    css_rules(h);
}

fn scss() -> Highlighter {
    let mut h = Highlighter::new(4);
    sass_rules(&mut h);
    h
}

fn sass() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("keyword", r"^\s*([=+])[A-Za-z_-]");
    sass_rules(&mut h);
    h
}

fn less() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"//.*$");
    h.keyword("reference", r"@@[A-Za-z_-][\w-]*|@\{[A-Za-z_-][\w-]*\}");
    h.keyword("function", r"([.#][A-Za-z_-][\w-]*)\s*\(");
    add_keywords(&mut h, &["and", "not", "when"]);
    css_rules(&mut h);
    h
}

fn nix() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", r"/\*", r"\*/", false);
    h.keyword("comment", r"#.*$");
    h.bounded_interp("string", "\"", "\"", r"\$\{", r"\}", true);
    // Do not end an indented string at the start of a dollar or backslash escape.
    h.bounded_interp("string", "''", r"('')(?:[^'$\\]|$)", r"\$\{", r"\}", false);
    h.keyword("string", r"<[A-Za-z0-9_./-]+>|(?:\.\.?/|~/)[\w./+~-]+");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"\b\d+(?:\.\d+)?(?:[eE][+-]?\d+)?\b");
    add_keywords(
        &mut h,
        &[
            "assert", "else", "if", "in", "inherit", "let", "null", "or", "rec", "then", "with",
        ],
    );
    h.keyword("namespace", r"\b(builtins)\.");
    h.keyword("key", r"\b([A-Za-z_][\w'-]*)\s*=(?:[^=]|$)");
    h.keyword("operator", r"//|\+\+|->|[=!<>]=|&&|\|\||[=+*/?!<>-]");
    h
}

fn protobuf() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    double_quoted(&mut h);
    h.bounded("string", "'", "'", true);
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)-?\b(?:0x[\da-f]+|\d+(?:\.\d+)?(?:e[+-]?\d+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "bool",
            "bytes",
            "double",
            "edition",
            "enum",
            "extend",
            "extensions",
            "fixed32",
            "fixed64",
            "float",
            "group",
            "import",
            "int32",
            "int64",
            "map",
            "max",
            "message",
            "oneof",
            "option",
            "optional",
            "package",
            "public",
            "repeated",
            "required",
            "reserved",
            "returns",
            "rpc",
            "service",
            "sfixed32",
            "sfixed64",
            "sint32",
            "sint64",
            "stream",
            "string",
            "syntax",
            "to",
            "uint32",
            "uint64",
            "weak",
        ],
    );
    h.keyword(
        "struct",
        r"\b(?:enum|message|service|oneof)\s+([A-Za-z_]\w*)",
    );
    h.keyword("function", r"\brpc\s+([A-Za-z_]\w*)");
    h.keyword("operator", r"[=<>;{}\[\]]");
    h
}

fn elm() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", r"\{-", r"-\}", false);
    h.keyword("comment", r"--.*$");
    h.bounded("string", "\"\"\"", "\"\"\"", true);
    double_quoted(&mut h);
    h.keyword("character", r"'(?:[^'\\]|\\.)'");
    h.keyword("boolean", r"\b(?:True|False)\b");
    h.keyword(
        "digit",
        r"\b(?:0x[\da-fA-F]+|\d+(?:\.\d+)?(?:[eE][+-]?\d+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "alias", "as", "case", "else", "exposing", "if", "import", "in", "infix", "let",
            "module", "of", "port", "then", "type",
        ],
    );
    h.keyword("namespace", r"\b([A-Z]\w*(?:\.[A-Z]\w*)*)\.");
    h.keyword("struct", r"\b[A-Z]\w*");
    h.keyword("function", r"^([a-z]\w*)\s*(?::|(?:[a-z_]\w*\s+)*=)");
    h.keyword(
        "operator",
        r"<\|[=]?|\|>|\+\+|::|->|<<|>>|//|/=|[=<>]=|&&|\|\||[=+*/^<>|-]",
    );
    h
}

fn ada() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"--.*$");
    h.bounded("string", "\"", "\"", false);
    h.keyword("character", r"'[^']'");
    h.keyword("attribute", r"'[A-Za-z]\w*");
    h.keyword("boolean", r"(?i)\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:\d[\d_]*#[\da-f_]+(?:\.[\da-f_]+)?#|\d[\d_]*(?:\.[\d_]+)?)(?:e[+-]?[\d_]+)?",
    );
    add_keywords_case_indep(
        &mut h,
        &[
            "abort",
            "abs",
            "abstract",
            "accept",
            "access",
            "aliased",
            "all",
            "and",
            "array",
            "at",
            "begin",
            "body",
            "case",
            "constant",
            "declare",
            "delay",
            "delta",
            "digits",
            "do",
            "else",
            "elsif",
            "end",
            "entry",
            "exception",
            "exit",
            "for",
            "function",
            "generic",
            "goto",
            "if",
            "in",
            "interface",
            "is",
            "limited",
            "loop",
            "mod",
            "new",
            "not",
            "null",
            "of",
            "or",
            "others",
            "out",
            "overriding",
            "package",
            "parallel",
            "pragma",
            "private",
            "procedure",
            "protected",
            "raise",
            "range",
            "record",
            "rem",
            "renames",
            "requeue",
            "return",
            "reverse",
            "select",
            "separate",
            "some",
            "subtype",
            "synchronized",
            "tagged",
            "task",
            "terminate",
            "then",
            "type",
            "until",
            "use",
            "when",
            "while",
            "with",
            "xor",
        ],
    );
    h.keyword("operator", r":=|=>|\*\*|\.\.|/=|[<>]=|<<|>>|[&=+*/<>-]");
    h.keyword("struct", r"(?i)\b(?:type|subtype)\s+([a-z]\w*)");
    h.keyword("function", r"(?i)\b(?:function|procedure)\s+([a-z]\w*)");
    calls(&mut h);
    h
}

fn gdscript() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    for delimiter in ["\"\"\"", "'''", "\"", "'"] {
        h.bounded("string", delimiter, delimiter, true);
    }
    h.keyword("attribute", r"@[A-Za-z_]\w*");
    h.keyword("reference", r"[$%][A-Za-z_][\w/]*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "and",
            "as",
            "assert",
            "await",
            "break",
            "breakpoint",
            "class",
            "class_name",
            "const",
            "continue",
            "elif",
            "else",
            "enum",
            "extends",
            "for",
            "func",
            "if",
            "in",
            "is",
            "match",
            "not",
            "null",
            "or",
            "pass",
            "preload",
            "return",
            "self",
            "signal",
            "static",
            "super",
            "var",
            "void",
            "when",
            "while",
        ],
    );
    h.keyword("operator", r"->|:=|\*\*=?|<<=?|>>=?|[=!<>]=|[=+*/%&|^<>~-]");
    h.keyword("struct", r"\b(?:class|class_name|enum)\s+([A-Za-z_]\w*)");
    h.keyword("function", r"\bsignal\s+([A-Za-z_]\w*)");
    calls(&mut h);
    h
}

fn haxe() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    h.keyword("string", r"~/(?:\\.|[^/\\])+/[a-z]*");
    double_quoted(&mut h);
    h.bounded_interp("string", "'", "'", r"\$\{", r"\}", true);
    h.keyword(
        "attribute",
        r"@:?[\w.]+|^\s*(#(?:if|elseif|else|end|error|line)\b)",
    );
    h.keyword("macro", r"\$[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f]+|\d+(?:\.\d+)?(?:e[+-]?\d+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "abstract",
            "as",
            "break",
            "case",
            "cast",
            "catch",
            "class",
            "continue",
            "default",
            "do",
            "dynamic",
            "else",
            "enum",
            "extends",
            "extern",
            "final",
            "for",
            "function",
            "if",
            "implements",
            "import",
            "in",
            "inline",
            "interface",
            "is",
            "macro",
            "new",
            "null",
            "operator",
            "overload",
            "override",
            "package",
            "private",
            "public",
            "return",
            "static",
            "super",
            "switch",
            "this",
            "throw",
            "try",
            "typedef",
            "untyped",
            "using",
            "var",
            "while",
        ],
    );
    h.keyword(
        "operator",
        r"->|=>|\.\.\.|\?\?=?|\?\.|>>>=?|<<=?|[=!<>]=|&&|\|\||[=+*/%<>?-]",
    );
    h.keyword(
        "struct",
        r"\b(?:class|enum|abstract|interface|typedef)\s+([A-Za-z_]\w*)",
    );
    calls(&mut h);
    h
}

fn pascal() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("attribute", r"\{\$", r"\}", false);
    h.bounded("attribute", r"\(\*\$", r"\*\)", false);
    h.bounded("comment", r"\{", r"\}", false);
    h.bounded("comment", r"\(\*", r"\*\)", false);
    h.keyword("comment", r"//.*$");
    h.bounded("string", "'", "'", false);
    h.keyword("character", r"#(?:\$[\da-fA-F]+|\d+)");
    h.keyword("boolean", r"(?i)\b(?:true|false)\b");
    h.keyword(
        "digit",
        r"(?i)\$[\da-f]+\b|%[01]+\b|&[0-7]+\b|\b\d+(?:\.\d+)?(?:e[+-]?\d+)?\b",
    );
    add_keywords_case_indep(
        &mut h,
        &[
            "and",
            "array",
            "as",
            "asm",
            "begin",
            "case",
            "class",
            "const",
            "constructor",
            "destructor",
            "div",
            "do",
            "downto",
            "else",
            "end",
            "except",
            "exports",
            "file",
            "finalization",
            "finally",
            "for",
            "function",
            "goto",
            "if",
            "implementation",
            "in",
            "inherited",
            "initialization",
            "interface",
            "is",
            "label",
            "library",
            "mod",
            "nil",
            "not",
            "object",
            "of",
            "operator",
            "or",
            "out",
            "packed",
            "procedure",
            "program",
            "property",
            "raise",
            "record",
            "repeat",
            "set",
            "shl",
            "shr",
            "then",
            "threadvar",
            "to",
            "try",
            "type",
            "unit",
            "until",
            "uses",
            "var",
            "while",
            "with",
            "xor",
        ],
    );
    h.keyword("operator", r":=|\.\.|<>|<=|>=|[=+*/<>@^-]");
    h.keyword(
        "function",
        r"(?i)\b(?:constructor|destructor|procedure|function)\s+([A-Za-z_][\w.]*)",
    );
    calls(&mut h);
    h
}

fn cobol() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"^(?:[0-9 ]{6})([*/].*)$|\*>.*$");
    h.keyword("attribute", r"^\s*>>[A-Za-z][\w-]*");
    double_quoted(&mut h);
    h.bounded("string", "'", "'", false);
    h.keyword("digit", r"(?i)\b[0-9]+(?:[.,][0-9]+)?\b");
    h.keyword("boolean", r"(?i)\b(?:true|false)\b");
    h.keyword("keyword", r"(?i)(?:^|[^-\w])((?:end-[a-z]+|zero(?:es|s)?|spaces|high-values?|low-values?|working-storage|local-storage))\b");
    add_keywords_case_indep(
        &mut h,
        &[
            "accept",
            "add",
            "allocate",
            "alter",
            "call",
            "cancel",
            "close",
            "compute",
            "continue",
            "copy",
            "data",
            "delete",
            "display",
            "division",
            "else",
            "environment",
            "evaluate",
            "exit",
            "file",
            "free",
            "function",
            "goback",
            "identification",
            "if",
            "initialize",
            "inspect",
            "linkage",
            "merge",
            "move",
            "multiply",
            "open",
            "perform",
            "pic",
            "picture",
            "procedure",
            "read",
            "redefines",
            "return",
            "rewrite",
            "section",
            "set",
            "sort",
            "stop",
            "string",
            "subtract",
            "unstring",
            "usage",
            "value",
            "when",
            "write",
        ],
    );
    h.keyword("operator", r"\*\*|[<>]=|[+*/<>=-]");
    h
}

fn raku() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", r"^=begin\s+pod\b", r"^=end\s+pod\b", false);
    h.keyword("comment", r"#.*$");
    h.bounded_interp("string", "\"", "\"", r"\{", r"\}", true);
    h.bounded("string", "'", "'", true);
    h.bounded("string", r"\bq[qwx]?\{", r"\}", true);
    h.keyword(
        "reference",
        r"[$@%&](?:[!.*?^:=~])?[A-Za-z_]\w*(?:[-'][A-Za-z_]\w*|::[A-Za-z_]\w*)*",
    );
    h.keyword("boolean", r"\b(?:True|False)\b");
    h.keyword(
        "digit",
        r"(?i)\b(?:0x[\da-f_]+|0b[01_]+|0o[0-7_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)\b",
    );
    add_keywords(
        &mut h,
        &[
            "augment", "class", "constant", "default", "die", "does", "else", "elsif", "enum",
            "for", "gather", "given", "grammar", "has", "if", "is", "last", "loop", "method",
            "module", "multi", "my", "next", "Nil", "only", "our", "proto", "regex", "repeat",
            "require", "return", "role", "rule", "say", "state", "sub", "subset", "take", "token",
            "try", "unit", "unless", "until", "use", "when", "where", "while", "with", "without",
        ],
    );
    h.keyword(
        "operator",
        r"==>|<==|=>|->|::=|\.\.^?|\*\*|//|~~|[=!<>]=|&&|\|\||[=+*/~<>|-]",
    );
    h.keyword(
        "struct",
        r"\b(?:class|enum|grammar|module|role)\s+([A-Za-z_][\w:]*)",
    );
    h.keyword(
        "function",
        r"\b(?:method|sub|regex|rule|token)\s+([A-Za-z_][\w-]*)",
    );
    calls(&mut h);
    h
}

fn jq() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    h.bounded_interp("string", "\"", "\"", r"\\\(", r"\)", true);
    h.keyword("reference", r"\$[A-Za-z_]\w*(?:::[A-Za-z_]\w*)*");
    h.keyword("attribute", r"@[A-Za-z_]\w*");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?");
    add_keywords(
        &mut h,
        &[
            "and", "as", "break", "catch", "def", "elif", "else", "end", "foreach", "if", "import",
            "include", "label", "module", "not", "null", "or", "reduce", "then", "try",
        ],
    );
    h.keyword("function", r"\bdef\s+([A-Za-z_]\w*)");
    calls(&mut h);
    h.keyword("operator", r"//=?|\|=|[+\-*/%]=|[=!<>]=|\.\.|[|=+*/%<>?-]");
    h
}

fn jsonc() -> Highlighter {
    let mut h = json_syntax_highlighter().clone();
    c_comments(&mut h);
    h
}

fn json5() -> Highlighter {
    let mut h = Highlighter::new(4);
    c_comments(&mut h);
    double_quoted(&mut h);
    h.bounded("string", "'", "'", true);
    h.keyword("key", r"(?:^|[{,])\s*([\p{L}_$][\w$]*)\s*:");
    h.keyword("boolean", r"\b(?:true|false)\b");
    add_keywords(&mut h, &["null"]);
    h.keyword(
        "digit",
        r"[+-]?(?:0[xX][\da-fA-F]+|(?:\d+(?:\.\d*)?|\.\d+)(?:[eE][+-]?\d+)?|Infinity\b|NaN\b)",
    );
    h.keyword("operator", r"[{}\[\]:,]");
    h
}

fn ini() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"^\s*([;#].*)$");
    h.keyword("table", r"^\s*(\[[^\]]+\])");
    h.keyword("key", r"^\s*([^=:#;\s][^=:#;]*?)[ \t]*(?:=|:)");
    h.keyword("reference", r"%\([^)]+\)s|\$\{[^}]+\}");
    h.keyword("string", r#"^\s*[^;#=]+[=:]\s*("[^"]*"|'[^']*')"#);
    h.keyword("boolean", r"(?i)\b(?:on|off|yes|no|true|false)\b");
    h.keyword("digit", r"[+-]?\b\d+(?:\.\d+)?\b");
    h.keyword("operator", r"[=:]");
    h
}

fn dotenv() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"(?:^|\s)(#.*)$");
    h.keyword("keyword", r"^\s*(export)\s+");
    h.keyword("key", r"^\s*(?:export\s+)?([A-Za-z_][\w.-]*)\s*=");
    h.bounded_interp("string", r#"=\s*(")"#, "\"", r"\$\{", r"\}", true);
    h.bounded("string", r"=\s*(')", "'", false);
    h.keyword("reference", r"\$(?:\{[^}]+\}|[A-Za-z_]\w*)");
    h.keyword("operator", r"=");
    h
}

fn nginx() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    double_quoted(&mut h);
    h.bounded("string", "'", "'", true);
    h.keyword("reference", r"\$(?:\{[A-Za-z_]\w*\}|[A-Za-z_]\w*|[1-9])");
    h.keyword("boolean", r"\b(?:on|off)\b");
    h.keyword("digit", r"\b\d+(?:\.\d+)?(?:[kKmMgG]|ms|[smhdwy])?\b");
    add_keywords(
        &mut h,
        &[
            "events",
            "http",
            "if",
            "include",
            "limit_except",
            "location",
            "map",
            "server",
            "split_clients",
            "stream",
            "types",
            "upstream",
        ],
    );
    h.keyword("attribute", r"^\s*([a-z][a-z_0-9]*)\s+");
    h.keyword("operator", r"~\*?|[={}!;]");
    h
}

fn rego() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    double_quoted(&mut h);
    h.bounded("string", "\x60", "\x60", false);
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"-?(?:0|[1-9]\d*)(?:\.\d+)?(?:[eE][+-]?\d+)?");
    add_keywords(
        &mut h,
        &[
            "as", "contains", "default", "else", "every", "if", "import", "in", "not", "null",
            "package", "some", "with",
        ],
    );
    h.keyword("reference", r"\b(?:data|input)(?:\.[A-Za-z_]\w*)*");
    h.keyword("function", r"\b([A-Za-z_]\w*(?:\.[A-Za-z_]\w*)*)\s*\(");
    h.keyword("operator", r":=|[=!<>]=|[=+*/%<>&|{}-]");
    h
}

fn cue() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"//.*$");
    for delimiter in ["\"\"\"", "'''", "\"", "'"] {
        h.bounded_interp("string", delimiter, delimiter, r"\\\(", r"\)", true);
    }
    h.keyword("attribute", r"@[A-Za-z_]\w*");
    h.keyword("reference", r"_?#[A-Za-z_]\w*");
    h.keyword("key", r"\b([A-Za-z_]\w*)[?!]?\s*:(?:[^:=]|$)");
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f_]+|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.[\d_]+)?(?:e[+-]?[\d_]+)?)(?:[kmgtp]i?)?\b");
    add_keywords(
        &mut h,
        &[
            "bool", "bytes", "float", "for", "if", "import", "in", "int", "let", "null", "number",
            "package", "string",
        ],
    );
    h.keyword(
        "operator",
        r"\.\.\.|_\|_|=~|!~|[=!<>]=|&&|\|\||[=:?!&|+*/<>-]",
    );
    calls(&mut h);
    h
}

fn shader_literals(h: &mut Highlighter) {
    c_comments(h);
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f]+(?:\.[\da-f]+)?(?:p[+-]?\d+)?|\d+(?:\.\d*)?(?:e[+-]?\d+)?)(?:[uifh]|lf)?\b");
    h.keyword(
        "operator",
        r"->|::|<<=?|>>=?|\+\+|--|[=!<>]=|&&|\|\||[+*/%&|^=!<>~-]",
    );
}

fn wgsl() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("attribute", r"@[A-Za-z_]\w*");
    shader_literals(&mut h);
    add_keywords(
        &mut h,
        &[
            "alias",
            "array",
            "atomic",
            "bool",
            "break",
            "case",
            "const",
            "const_assert",
            "continue",
            "continuing",
            "default",
            "diagnostic",
            "discard",
            "else",
            "enable",
            "f16",
            "f32",
            "fn",
            "for",
            "i32",
            "if",
            "let",
            "loop",
            "mat[234]x[234][fh]?",
            "override",
            "private",
            "ptr",
            "read",
            "read_write",
            "requires",
            "return",
            "sampler",
            "sampler_comparison",
            "storage",
            "struct",
            "switch",
            "texture_\\w+",
            "u32",
            "uniform",
            "var",
            "vec[234][fhiu]?",
            "while",
            "workgroup",
            "write",
        ],
    );
    h.keyword("struct", r"\b(?:struct|alias)\s+([A-Za-z_]\w*)");
    calls(&mut h);
    h
}

fn glsl() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("attribute", r"^\s*(#\s*[A-Za-z_]\w*)");
    shader_literals(&mut h);
    add_keywords(
        &mut h,
        &[
            "attribute",
            "bool",
            "break",
            "buffer",
            "case",
            "centroid",
            "coherent",
            "const",
            "continue",
            "default",
            "discard",
            "do",
            "double",
            "else",
            "flat",
            "float",
            "for",
            "highp",
            "if",
            "in",
            "inout",
            "int",
            "invariant",
            "layout",
            "lowp",
            "[dbiu]?vec[234]",
            "d?mat[234](?:x[234])?",
            "mediump",
            "noperspective",
            "out",
            "precise",
            "precision",
            "readonly",
            "restrict",
            "return",
            "[iu]?sampler\\w*",
            "[iu]?image\\w*",
            "shared",
            "smooth",
            "struct",
            "subroutine",
            "switch",
            "uint",
            "uniform",
            "varying",
            "void",
            "volatile",
            "while",
            "writeonly",
        ],
    );
    h.keyword("reference", r"\bgl_[A-Za-z_]\w*");
    h.keyword("struct", r"\bstruct\s+([A-Za-z_]\w*)");
    calls(&mut h);
    h
}

fn hlsl() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword(
        "attribute",
        r"^\s*(#\s*[A-Za-z_]\w*)|\[(?:branch|flatten|loop|unroll|numthreads(?:\([^)]*\))?)\]",
    );
    shader_literals(&mut h);
    double_quoted(&mut h);
    h.keyword(
        "attribute",
        r"(?i):\s*((?:sv_[a-z]\w*|position\d*|texcoord\d*|color\d*|normal\d*))\b",
    );
    h.keyword(
        "keyword",
        r"\b(?:bool|double|float|half|int|uint|min16float|min16int)(?:[1-4](?:x[1-4])?)?\b",
    );
    add_keywords(
        &mut h,
        &[
            "break",
            "case",
            "cbuffer",
            "centroid",
            "const",
            "continue",
            "default",
            "discard",
            "do",
            "else",
            "for",
            "groupshared",
            "if",
            "in",
            "inline",
            "inout",
            "matrix",
            "namespace",
            "nointerpolation",
            "out",
            "packoffset",
            "precise",
            "register",
            "return",
            "row_major",
            "column_major",
            "SamplerState",
            "SamplerComparisonState",
            "static",
            "struct",
            "switch",
            "tbuffer",
            "Texture\\w*",
            "RWTexture\\w*",
            "StructuredBuffer",
            "RWStructuredBuffer",
            "uniform",
            "vector",
            "void",
            "while",
        ],
    );
    h.keyword("struct", r"\b(?:struct|cbuffer|tbuffer)\s+([A-Za-z_]\w*)");
    calls(&mut h);
    h
}

fn wat() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.bounded("comment", r"\(;", r";\)", false);
    h.keyword("comment", r";;.*$");
    double_quoted(&mut h);
    h.keyword("reference", r#"\$[^\s()"';]+"#);
    h.keyword("digit", r"(?i)(?:^|[\s(])([+-]?(?:0x[\da-f_]+(?:\.[\da-f_]*)?(?:p[+-]?[\d_]+)?|\d[\d_]*(?:\.[\d_]*)?(?:e[+-]?[\d_]+)?|inf|nan(?::0x[\da-f_]+)?))");
    h.keyword("keyword", r"\b(?:[if](?:32|64)|v128|local|global|memory|table|ref|struct|array|data|elem)\.[a-z][\w.]*");
    add_keywords(
        &mut h,
        &[
            "array",
            "block",
            "br",
            "br_if",
            "br_table",
            "call",
            "call_indirect",
            "data",
            "drop",
            "elem",
            "else",
            "end",
            "export",
            "externref",
            "f32",
            "f64",
            "func",
            "funcref",
            "global",
            "i32",
            "i64",
            "if",
            "import",
            "local",
            "loop",
            "memory",
            "module",
            "mut",
            "nop",
            "param",
            "ref",
            "result",
            "return",
            "select",
            "start",
            "struct",
            "table",
            "then",
            "type",
            "unreachable",
            "v128",
        ],
    );
    h.keyword("operator", r"[()]");
    h
}

fn meson() -> Highlighter {
    let mut h = Highlighter::new(4);
    h.keyword("comment", r"#.*$");
    h.bounded("string", "'''", "'''", false);
    h.bounded("string", r"\bf'", "'", true);
    h.bounded("string", "'", "'", true);
    h.keyword("boolean", r"\b(?:true|false)\b");
    h.keyword("digit", r"(?i)\b(?:0x[\da-f]+|0b[01]+|0o[0-7]+|\d+)\b");
    add_keywords(
        &mut h,
        &[
            "and",
            "break",
            "continue",
            "else",
            "elif",
            "endif",
            "endforeach",
            "foreach",
            "if",
            "in",
            "not",
            "or",
        ],
    );
    h.keyword("operator", r"\+=|[=!<>]=|[=+*/%<>?:-]");
    calls(&mut h);
    h
}
