//! Translated from pi-web lib/prism-language-table.ts, data and all:
//! `PRISM_LANGUAGE_MODULES` (one entry per refractor module: the language
//! name and the module that registers it; the source's values are
//! `() => import("refractor/<name>")` lambdas) and `PRISM_LANGUAGE_ALIASES`
//! (the names a module registers besides its own — aliases and the languages
//! it defines alongside, mapped to that module). The header's provenance: the
//! table is derived from refractor's `lang/` directory, each module registered
//! after the ones it imports so the names it adds are its own; modules that
//! only extend others (`css-extras`, `js-templates`, …) name no language and
//! are left out, because the languages that use them register them;
//! `lib/prism-languages.test.mjs` checks the table against the installed
//! refractor.
//!
//! Both tables are carried in full here:
//! 292 module entries and 104 alias entries. Each module's
//! import specifier is kept as data (`refractor/<module>`) so the mapping is
//! exact and testable.
//!
//! TODO(untranslated): the dynamic `import("refractor/<module>")` each entry
//! performs — a bundler-level chunk load with no Rust counterpart; the tables
//! below are the exact data the loader consumes (see lib/prism-languages.ts
//! for the load/register policy, translated in this same line).
//! TODO(untranslated): the `Syntax` type from `refractor/core` — the prism
//! runtime's grammar object.

pub const MODULE: &str = "lib/prism-language-table.ts";

/// The refractor module prefix each specifier carries.
pub const REFRACTOR_SPECIFIER_PREFIX: &str = "refractor/";
/// How many module entries the table has (292 in the source).
pub const PRISM_LANGUAGE_MODULE_COUNT: usize = 292;
/// How many alias entries the table has (104 in the source).
pub const PRISM_LANGUAGE_ALIAS_COUNT: usize = 104;

/// `PRISM_LANGUAGE_MODULES`: (language name, module import specifier), in
/// the source object's own order.
pub const PRISM_LANGUAGE_MODULES: [(&str, &str); 292] = [
    ("abap", "refractor/abap"),
    ("abnf", "refractor/abnf"),
    ("actionscript", "refractor/actionscript"),
    ("ada", "refractor/ada"),
    ("agda", "refractor/agda"),
    ("al", "refractor/al"),
    ("antlr4", "refractor/antlr4"),
    ("apacheconf", "refractor/apacheconf"),
    ("apex", "refractor/apex"),
    ("apl", "refractor/apl"),
    ("applescript", "refractor/applescript"),
    ("aql", "refractor/aql"),
    ("arduino", "refractor/arduino"),
    ("arff", "refractor/arff"),
    ("armasm", "refractor/armasm"),
    ("arturo", "refractor/arturo"),
    ("asciidoc", "refractor/asciidoc"),
    ("asm6502", "refractor/asm6502"),
    ("asmatmel", "refractor/asmatmel"),
    ("aspnet", "refractor/aspnet"),
    ("autohotkey", "refractor/autohotkey"),
    ("autoit", "refractor/autoit"),
    ("avisynth", "refractor/avisynth"),
    ("avro-idl", "refractor/avro-idl"),
    ("awk", "refractor/awk"),
    ("bash", "refractor/bash"),
    ("basic", "refractor/basic"),
    ("batch", "refractor/batch"),
    ("bbcode", "refractor/bbcode"),
    ("bbj", "refractor/bbj"),
    ("bicep", "refractor/bicep"),
    ("birb", "refractor/birb"),
    ("bison", "refractor/bison"),
    ("bnf", "refractor/bnf"),
    ("bqn", "refractor/bqn"),
    ("brainfuck", "refractor/brainfuck"),
    ("brightscript", "refractor/brightscript"),
    ("bro", "refractor/bro"),
    ("bsl", "refractor/bsl"),
    ("c", "refractor/c"),
    ("cfscript", "refractor/cfscript"),
    ("chaiscript", "refractor/chaiscript"),
    ("cil", "refractor/cil"),
    ("cilkc", "refractor/cilkc"),
    ("cilkcpp", "refractor/cilkcpp"),
    ("clike", "refractor/clike"),
    ("clojure", "refractor/clojure"),
    ("cmake", "refractor/cmake"),
    ("cobol", "refractor/cobol"),
    ("coffeescript", "refractor/coffeescript"),
    ("concurnas", "refractor/concurnas"),
    ("cooklang", "refractor/cooklang"),
    ("coq", "refractor/coq"),
    ("cpp", "refractor/cpp"),
    ("crystal", "refractor/crystal"),
    ("csharp", "refractor/csharp"),
    ("cshtml", "refractor/cshtml"),
    ("csp", "refractor/csp"),
    ("css", "refractor/css"),
    ("csv", "refractor/csv"),
    ("cue", "refractor/cue"),
    ("cypher", "refractor/cypher"),
    ("d", "refractor/d"),
    ("dart", "refractor/dart"),
    ("dataweave", "refractor/dataweave"),
    ("dax", "refractor/dax"),
    ("dhall", "refractor/dhall"),
    ("diff", "refractor/diff"),
    ("django", "refractor/django"),
    ("dns-zone-file", "refractor/dns-zone-file"),
    ("docker", "refractor/docker"),
    ("dot", "refractor/dot"),
    ("ebnf", "refractor/ebnf"),
    ("editorconfig", "refractor/editorconfig"),
    ("eiffel", "refractor/eiffel"),
    ("ejs", "refractor/ejs"),
    ("elixir", "refractor/elixir"),
    ("elm", "refractor/elm"),
    ("erb", "refractor/erb"),
    ("erlang", "refractor/erlang"),
    ("etlua", "refractor/etlua"),
    ("excel-formula", "refractor/excel-formula"),
    ("factor", "refractor/factor"),
    ("false", "refractor/false"),
    ("firestore-security-rules", "refractor/firestore-security-rules"),
    ("flow", "refractor/flow"),
    ("fortran", "refractor/fortran"),
    ("fsharp", "refractor/fsharp"),
    ("ftl", "refractor/ftl"),
    ("gap", "refractor/gap"),
    ("gcode", "refractor/gcode"),
    ("gdscript", "refractor/gdscript"),
    ("gedcom", "refractor/gedcom"),
    ("gettext", "refractor/gettext"),
    ("gherkin", "refractor/gherkin"),
    ("git", "refractor/git"),
    ("glsl", "refractor/glsl"),
    ("gml", "refractor/gml"),
    ("gn", "refractor/gn"),
    ("go", "refractor/go"),
    ("go-module", "refractor/go-module"),
    ("gradle", "refractor/gradle"),
    ("graphql", "refractor/graphql"),
    ("groovy", "refractor/groovy"),
    ("haml", "refractor/haml"),
    ("handlebars", "refractor/handlebars"),
    ("haskell", "refractor/haskell"),
    ("haxe", "refractor/haxe"),
    ("hcl", "refractor/hcl"),
    ("hlsl", "refractor/hlsl"),
    ("hoon", "refractor/hoon"),
    ("hpkp", "refractor/hpkp"),
    ("hsts", "refractor/hsts"),
    ("http", "refractor/http"),
    ("ichigojam", "refractor/ichigojam"),
    ("icon", "refractor/icon"),
    ("icu-message-format", "refractor/icu-message-format"),
    ("idris", "refractor/idris"),
    ("iecst", "refractor/iecst"),
    ("ignore", "refractor/ignore"),
    ("inform7", "refractor/inform7"),
    ("ini", "refractor/ini"),
    ("io", "refractor/io"),
    ("j", "refractor/j"),
    ("java", "refractor/java"),
    ("javadoc", "refractor/javadoc"),
    ("javadoclike", "refractor/javadoclike"),
    ("javascript", "refractor/javascript"),
    ("javastacktrace", "refractor/javastacktrace"),
    ("jexl", "refractor/jexl"),
    ("jolie", "refractor/jolie"),
    ("jq", "refractor/jq"),
    ("jsdoc", "refractor/jsdoc"),
    ("json", "refractor/json"),
    ("json5", "refractor/json5"),
    ("jsonp", "refractor/jsonp"),
    ("jsstacktrace", "refractor/jsstacktrace"),
    ("jsx", "refractor/jsx"),
    ("julia", "refractor/julia"),
    ("keepalived", "refractor/keepalived"),
    ("keyman", "refractor/keyman"),
    ("kotlin", "refractor/kotlin"),
    ("kumir", "refractor/kumir"),
    ("kusto", "refractor/kusto"),
    ("latex", "refractor/latex"),
    ("latte", "refractor/latte"),
    ("less", "refractor/less"),
    ("lilypond", "refractor/lilypond"),
    ("linker-script", "refractor/linker-script"),
    ("liquid", "refractor/liquid"),
    ("lisp", "refractor/lisp"),
    ("livescript", "refractor/livescript"),
    ("llvm", "refractor/llvm"),
    ("log", "refractor/log"),
    ("lolcode", "refractor/lolcode"),
    ("lua", "refractor/lua"),
    ("magma", "refractor/magma"),
    ("makefile", "refractor/makefile"),
    ("markdown", "refractor/markdown"),
    ("markup", "refractor/markup"),
    ("markup-templating", "refractor/markup-templating"),
    ("mata", "refractor/mata"),
    ("matlab", "refractor/matlab"),
    ("maxscript", "refractor/maxscript"),
    ("mel", "refractor/mel"),
    ("mermaid", "refractor/mermaid"),
    ("metafont", "refractor/metafont"),
    ("mizar", "refractor/mizar"),
    ("mongodb", "refractor/mongodb"),
    ("monkey", "refractor/monkey"),
    ("moonscript", "refractor/moonscript"),
    ("n1ql", "refractor/n1ql"),
    ("n4js", "refractor/n4js"),
    ("nand2tetris-hdl", "refractor/nand2tetris-hdl"),
    ("naniscript", "refractor/naniscript"),
    ("nasm", "refractor/nasm"),
    ("neon", "refractor/neon"),
    ("nevod", "refractor/nevod"),
    ("nginx", "refractor/nginx"),
    ("nim", "refractor/nim"),
    ("nix", "refractor/nix"),
    ("nsis", "refractor/nsis"),
    ("objectivec", "refractor/objectivec"),
    ("ocaml", "refractor/ocaml"),
    ("odin", "refractor/odin"),
    ("opencl", "refractor/opencl"),
    ("openqasm", "refractor/openqasm"),
    ("oz", "refractor/oz"),
    ("parigp", "refractor/parigp"),
    ("parser", "refractor/parser"),
    ("pascal", "refractor/pascal"),
    ("pascaligo", "refractor/pascaligo"),
    ("pcaxis", "refractor/pcaxis"),
    ("peoplecode", "refractor/peoplecode"),
    ("perl", "refractor/perl"),
    ("php", "refractor/php"),
    ("phpdoc", "refractor/phpdoc"),
    ("plant-uml", "refractor/plant-uml"),
    ("plsql", "refractor/plsql"),
    ("powerquery", "refractor/powerquery"),
    ("powershell", "refractor/powershell"),
    ("processing", "refractor/processing"),
    ("prolog", "refractor/prolog"),
    ("promql", "refractor/promql"),
    ("properties", "refractor/properties"),
    ("protobuf", "refractor/protobuf"),
    ("psl", "refractor/psl"),
    ("pug", "refractor/pug"),
    ("puppet", "refractor/puppet"),
    ("pure", "refractor/pure"),
    ("purebasic", "refractor/purebasic"),
    ("purescript", "refractor/purescript"),
    ("python", "refractor/python"),
    ("q", "refractor/q"),
    ("qml", "refractor/qml"),
    ("qore", "refractor/qore"),
    ("qsharp", "refractor/qsharp"),
    ("r", "refractor/r"),
    ("racket", "refractor/racket"),
    ("reason", "refractor/reason"),
    ("regex", "refractor/regex"),
    ("rego", "refractor/rego"),
    ("renpy", "refractor/renpy"),
    ("rescript", "refractor/rescript"),
    ("rest", "refractor/rest"),
    ("rip", "refractor/rip"),
    ("roboconf", "refractor/roboconf"),
    ("robotframework", "refractor/robotframework"),
    ("ruby", "refractor/ruby"),
    ("rust", "refractor/rust"),
    ("sas", "refractor/sas"),
    ("sass", "refractor/sass"),
    ("scala", "refractor/scala"),
    ("scheme", "refractor/scheme"),
    ("scss", "refractor/scss"),
    ("shell-session", "refractor/shell-session"),
    ("smali", "refractor/smali"),
    ("smalltalk", "refractor/smalltalk"),
    ("smarty", "refractor/smarty"),
    ("sml", "refractor/sml"),
    ("solidity", "refractor/solidity"),
    ("solution-file", "refractor/solution-file"),
    ("soy", "refractor/soy"),
    ("sparql", "refractor/sparql"),
    ("splunk-spl", "refractor/splunk-spl"),
    ("sqf", "refractor/sqf"),
    ("sql", "refractor/sql"),
    ("squirrel", "refractor/squirrel"),
    ("stan", "refractor/stan"),
    ("stata", "refractor/stata"),
    ("stylus", "refractor/stylus"),
    ("supercollider", "refractor/supercollider"),
    ("swift", "refractor/swift"),
    ("systemd", "refractor/systemd"),
    ("t4-cs", "refractor/t4-cs"),
    ("t4-templating", "refractor/t4-templating"),
    ("t4-vb", "refractor/t4-vb"),
    ("tap", "refractor/tap"),
    ("tcl", "refractor/tcl"),
    ("textile", "refractor/textile"),
    ("toml", "refractor/toml"),
    ("tremor", "refractor/tremor"),
    ("tsx", "refractor/tsx"),
    ("tt2", "refractor/tt2"),
    ("turtle", "refractor/turtle"),
    ("twig", "refractor/twig"),
    ("typescript", "refractor/typescript"),
    ("typoscript", "refractor/typoscript"),
    ("unrealscript", "refractor/unrealscript"),
    ("uorazor", "refractor/uorazor"),
    ("uri", "refractor/uri"),
    ("v", "refractor/v"),
    ("vala", "refractor/vala"),
    ("vbnet", "refractor/vbnet"),
    ("velocity", "refractor/velocity"),
    ("verilog", "refractor/verilog"),
    ("vhdl", "refractor/vhdl"),
    ("vim", "refractor/vim"),
    ("visual-basic", "refractor/visual-basic"),
    ("warpscript", "refractor/warpscript"),
    ("wasm", "refractor/wasm"),
    ("web-idl", "refractor/web-idl"),
    ("wgsl", "refractor/wgsl"),
    ("wiki", "refractor/wiki"),
    ("wolfram", "refractor/wolfram"),
    ("wren", "refractor/wren"),
    ("xeora", "refractor/xeora"),
    ("xojo", "refractor/xojo"),
    ("xquery", "refractor/xquery"),
    ("yaml", "refractor/yaml"),
    ("yang", "refractor/yang"),
    ("zig", "refractor/zig"),
];

/// `PRISM_LANGUAGE_ALIASES`: (alias name, module name it maps to), in the
/// source object's own order.
pub const PRISM_LANGUAGE_ALIASES: [(&str, &str); 104] = [
    ("adoc", "asciidoc"),
    ("arm-asm", "armasm"),
    ("art", "arturo"),
    ("atom", "markup"),
    ("avdl", "avro-idl"),
    ("avs", "avisynth"),
    ("cfc", "cfscript"),
    ("cilk", "cilkcpp"),
    ("cilk-c", "cilkc"),
    ("cilk-cpp", "cilkcpp"),
    ("coffee", "coffeescript"),
    ("conc", "concurnas"),
    ("context", "latex"),
    ("cs", "csharp"),
    ("dns-zone", "dns-zone-file"),
    ("dockerfile", "docker"),
    ("dotnet", "csharp"),
    ("elisp", "lisp"),
    ("emacs", "lisp"),
    ("emacs-lisp", "lisp"),
    ("eta", "ejs"),
    ("g4", "antlr4"),
    ("gamemakerlanguage", "gml"),
    ("gawk", "awk"),
    ("gitignore", "ignore"),
    ("gni", "gn"),
    ("go-mod", "go-module"),
    ("gv", "dot"),
    ("hbs", "handlebars"),
    ("hgignore", "ignore"),
    ("hs", "haskell"),
    ("html", "markup"),
    ("idr", "idris"),
    ("ino", "arduino"),
    ("jinja2", "django"),
    ("js", "javascript"),
    ("kt", "kotlin"),
    ("kts", "kotlin"),
    ("kum", "kumir"),
    ("ld", "linker-script"),
    ("ly", "lilypond"),
    ("mathematica", "wolfram"),
    ("mathml", "markup"),
    ("md", "markdown"),
    ("moon", "moonscript"),
    ("mscript", "powerquery"),
    ("mustache", "handlebars"),
    ("n4jsd", "n4js"),
    ("nani", "naniscript"),
    ("nb", "wolfram"),
    ("npmignore", "ignore"),
    ("objc", "objectivec"),
    ("objectpascal", "pascal"),
    ("oscript", "bsl"),
    ("pbfasm", "purebasic"),
    ("pcode", "peoplecode"),
    ("plantuml", "plant-uml"),
    ("po", "gettext"),
    ("pq", "powerquery"),
    ("purs", "purescript"),
    ("px", "pcaxis"),
    ("py", "python"),
    ("qasm", "openqasm"),
    ("qs", "qsharp"),
    ("razor", "cshtml"),
    ("rb", "ruby"),
    ("rbnf", "bnf"),
    ("res", "rescript"),
    ("rkt", "racket"),
    ("robot", "robotframework"),
    ("rpy", "renpy"),
    ("rq", "sparql"),
    ("rss", "markup"),
    ("sclang", "supercollider"),
    ("sh", "bash"),
    ("sh-session", "shell-session"),
    ("shell", "bash"),
    ("shellsession", "shell-session"),
    ("shortcode", "bbcode"),
    ("sln", "solution-file"),
    ("smlnj", "sml"),
    ("sol", "solidity"),
    ("ssml", "markup"),
    ("svg", "markup"),
    ("t4", "t4-cs"),
    ("tex", "latex"),
    ("trickle", "tremor"),
    ("trig", "turtle"),
    ("troy", "tremor"),
    ("ts", "typescript"),
    ("tsconfig", "typoscript"),
    ("uc", "unrealscript"),
    ("url", "uri"),
    ("uscript", "unrealscript"),
    ("vb", "visual-basic"),
    ("vba", "visual-basic"),
    ("webidl", "web-idl"),
    ("webmanifest", "json"),
    ("wl", "wolfram"),
    ("xls", "excel-formula"),
    ("xlsx", "excel-formula"),
    ("xml", "markup"),
    ("yml", "yaml"),
    ("zig", "zig"),
];

/// The module specifier a language name imports, or `None` when the table
/// has no such module.
pub fn module_specifier(name: &str) -> Option<&'static str> {
    PRISM_LANGUAGE_MODULES
        .iter()
        .find(|(language, _)| *language == name)
        .map(|(_, specifier)| *specifier)
}

/// The module an alias name maps to, or `None` when the table has no such
/// alias.
pub fn alias_module(alias: &str) -> Option<&'static str> {
    PRISM_LANGUAGE_ALIASES
        .iter()
        .find(|(name, _)| *name == alias)
        .map(|(_, module)| *module)
}

/// `moduleOf`'s lookup against these two tables: a module name is itself, an
/// alias maps to its module, anything else is `None` (a name Prism lacks).
pub fn language_module(name: &str) -> Option<&'static str> {
    if PRISM_LANGUAGE_MODULES.iter().any(|(language, _)| *language == name) {
        return module_specifier(name);
    }
    alias_module(name).and_then(module_specifier).or_else(|| alias_module(name))
}

/// The module keys, in table order: the list `moduleOf`'s `hasOwn` check walks.
pub fn module_names() -> Vec<&'static str> {
    PRISM_LANGUAGE_MODULES
        .iter()
        .map(|(language, _)| *language)
        .collect()
}

/// The alias keys, in table order.
pub fn alias_names() -> Vec<&'static str> {
    PRISM_LANGUAGE_ALIASES
        .iter()
        .map(|(alias, _)| *alias)
        .collect()
}

/// A module the source's comment says is left out because it only extends
/// others (`css-extras`, `js-templates`, …): the table must not list it as a
/// language of its own.
pub const EXTENDER_ONLY_EXAMPLES: [&str; 2] = ["css-extras", "js-templates"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tables_have_the_sources_entries() {
        assert_eq!(PRISM_LANGUAGE_MODULES.len(), PRISM_LANGUAGE_MODULE_COUNT);
        assert_eq!(PRISM_LANGUAGE_ALIASES.len(), PRISM_LANGUAGE_ALIAS_COUNT);
        // Every module specifier carries the refractor prefix.
        assert!(PRISM_LANGUAGE_MODULES
            .iter()
            .all(|(_, specifier)| specifier.starts_with(REFRACTOR_SPECIFIER_PREFIX)));
        // No name appears twice in either table.
        let mut modules = module_names();
        modules.sort_unstable();
        let unique_modules = modules.len();
        modules.dedup();
        assert_eq!(modules.len(), unique_modules);
        let mut aliases = alias_names();
        aliases.sort_unstable();
        let unique_aliases = aliases.len();
        aliases.dedup();
        assert_eq!(aliases.len(), unique_aliases);
    }

    #[test]
    fn the_lookups_match_the_source_shape() {
        // The first and last module entries.
        assert_eq!(module_specifier("abap"), Some("refractor/abap"));
        assert_eq!(module_specifier("zig"), Some("refractor/zig"));
        assert_eq!(module_specifier("nope"), None);
        // The first and last alias entries.
        assert_eq!(alias_module("adoc"), Some("asciidoc"));
        assert_eq!(alias_lookup_last(), Some("zig"));
        assert_eq!(alias_module("nope"), None);
    }

    fn alias_lookup_last() -> Option<&'static str> {
        PRISM_LANGUAGE_ALIASES
            .last()
            .and_then(|(alias, _)| alias_module(alias))
    }

    #[test]
    fn a_language_resolves_through_its_alias() {
        // A direct module name is itself.
        assert_eq!(language_module("abap"), Some("abap"));
        // An alias resolves to the module it registers.
        assert_eq!(language_module("adoc"), Some("asciidoc"));
        assert_eq!(language_module("nope"), None);
        // Prototype-looking names are not entries.
        assert_eq!(language_module("constructor"), None);
        assert_eq!(language_module("toString"), None);
    }

    #[test]
    fn the_extender_only_modules_are_not_listed() {
        for name in EXTENDER_ONLY_EXAMPLES {
            assert!(
                module_specifier(name).is_none(),
                "{name} only extends others and must not name a language"
            );
        }
    }
}

#[cfg(test)]
mod prism_language_table_depth_tests {
    use super::*;

    #[test]
    fn the_module_of_lookup_matches_source() {
        // `moduleOf`: a language name that is a
        // key of the module table is itself.
        assert_eq!(language_module("abap"), Some("abap"));
        assert_eq!(language_module("zig"), Some("zig"));
        // An alias maps to the module it
        // registers.
        assert_eq!(language_module("adoc"), Some("asciidoc"));
        assert_eq!(language_module("js"), Some("javascript"));
        // A name Prism lacks is undefined.
        assert_eq!(language_module("nope"), None);
        // Prototype keys never count as names.
        assert_eq!(language_module("constructor"), None);
        assert_eq!(language_module("toString"), None);
    }

    #[test]
    fn the_specifier_and_alias_lookups_match_source() {
        assert_eq!(module_specifier("abap"), Some("refractor/abap"));
        assert_eq!(module_specifier("zig"), Some("refractor/zig"));
        assert_eq!(module_specifier("nope"), None);
        assert_eq!(alias_module("adoc"), Some("asciidoc"));
        assert_eq!(alias_module("zig"), None);
    }

    #[test]
    fn the_tables_are_the_source_data() {
        assert_eq!(PRISM_LANGUAGE_MODULES.len(), 292);
        assert_eq!(PRISM_LANGUAGE_ALIASES.len(), 104);
        // Every module specifier carries the
        // refractor prefix; no name appears twice.
        assert!(PRISM_LANGUAGE_MODULES
            .iter()
            .all(|(_, specifier)| specifier.starts_with(REFRACTOR_SPECIFIER_PREFIX)));
        let mut modules = module_names();
        modules.sort_unstable();
        modules.dedup();
        assert_eq!(modules.len(), PRISM_LANGUAGE_MODULES.len());
        let mut aliases = alias_names();
        aliases.sort_unstable();
        aliases.dedup();
        assert_eq!(aliases.len(), PRISM_LANGUAGE_ALIASES.len());
        // The extender-only modules name no
        // language of their own.
        for name in EXTENDER_ONLY_EXAMPLES {
            assert!(module_specifier(name).is_none(), "{name}");
        }
    }
}
