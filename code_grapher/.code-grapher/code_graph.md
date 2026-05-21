# Code Graph — Agent Summary
Generated: unix:1779369254 | Root: /Users/akhmadramadani/Documents/Projects/grapher/code_grapher

## Stats
- Source files : 17
- Total lines  : 2038
- Classes      : 16
- Functions    : 27
- Routes       : 0

## Languages
- rust: 17 files

## Entry Points
- src/main.rs

## Routes (0 total)
| Framework | Method | Pattern | Handler | File | Line |
|-----------|--------|---------|---------|------|------|

## Route → Handler Edges (0 edges)

## Import Edges (0 edges)

## Inheritance Edges (0 edges)

## Symbol Index (42 symbols)
  normalize_path [function] @ src/graph.rs:17
  build_graph [function] @ src/graph.rs:25
  Lang [Enum] @ src/lang.rs:8
  from_extension [function] @ src/lang.rs:24
  as_str [function] @ src/lang.rs:42
  parse_lang_filter [function] @ src/lang.rs:60
  Cli [Plain] @ src/main.rs:32
  main [function] @ src/main.rs:66
  CodeGraph [Plain] @ src/models.rs:7
  Meta [Plain] @ src/models.rs:24
  SourceFile [Plain] @ src/models.rs:36
  Import [Plain] @ src/models.rs:51
  ImportKind [Enum] @ src/models.rs:60
  Class [Plain] @ src/models.rs:68
  ClassKind [Enum] @ src/models.rs:86
  Field [Plain] @ src/models.rs:109
  Function [Plain] @ src/models.rs:117
  Route [Plain] @ src/models.rs:129
  RouteEdge [Plain] @ src/models.rs:138
  SymbolEntry [Plain] @ src/models.rs:149
  parse_csharp [function] @ src/parsers/csharp.rs:8
  DartRegex [Plain] @ src/parsers/dart.rs:10
  new [function] @ src/routes.rs:48
  dart_class_kind [function] @ src/parsers/dart.rs:40
  parse_dart_hierarchy [function] @ src/parsers/dart.rs:189
  count_braces_with_parens [function] @ src/parsers/dart.rs:199
  extract_dart_widget_refs [function] @ src/parsers/dart.rs:242
  parse_go [function] @ src/parsers/go.rs:8
  parse_java_kotlin [function] @ src/parsers/java_kotlin.rs:8
  parse_js_ts [function] @ src/parsers/js_ts.rs:8
  parse_php [function] @ src/parsers/php.rs:8
  parse_python [function] @ src/parsers/python.rs:8
  parse_ruby [function] @ src/parsers/ruby.rs:8
  parse_rust [function] @ src/parsers/rust_lang.rs:8
  parse_swift [function] @ src/parsers/swift.rs:8
  RoutePatterns [Plain] @ src/routes.rs:8
  next_def_name [function] @ src/routes.rs:415
  extract_ts_fn_name [function] @ src/routes.rs:426
  next_java_fn_name [function] @ src/routes.rs:431
  next_rust_fn_name [function] @ src/routes.rs:445
  next_csharp_fn_name [function] @ src/routes.rs:457
  write_summary [function] @ src/summary.rs:9
