use regex::Regex;

use crate::lang::Lang;
use crate::models::Route;

// ─── ROUTE DETECTION ─────────────────────────────────────────────────────────

pub struct RoutePatterns {
    // Python
    django_path: Regex,
    flask_route: Regex,
    fastapi_route: Regex,

    // JS/TS
    express_route: Regex,
    nestjs_controller: Regex,
    nestjs_method: Regex,
    nestjs_resolver: Regex,
    nestjs_message: Regex,
    react_router: Regex,

    // PHP
    laravel_route: Regex,

    // Ruby
    rails_route: Regex,

    // Java/Kotlin
    spring_mapping: Regex,

    // Go
    gin_route: Regex,
    gorilla_route: Regex,

    // Rust
    axum_route: Regex,
    actix_route: Regex,
    rocket_route: Regex,

    // C#
    aspnet_attr: Regex,

    // Swift
    vapor_route: Regex,
}

impl RoutePatterns {
    pub fn new() -> Self {
        Self {
            django_path: Regex::new(
                r#"(?:path|re_path|url)\(\s*[r]?['"]([^'"]+)['"]\s*,\s*([\w.]+)"#
            ).unwrap(),

            flask_route: Regex::new(
                r#"@(?:\w+\.)+route\(\s*['"]([^'"]+)['"]\s*(?:,\s*methods\s*=\s*\[([^\]]*)\])?"#
            ).unwrap(),

            fastapi_route: Regex::new(
                r#"@(?:\w+)\.(get|post|put|patch|delete|head|options|trace)\(\s*['"]([^'"]+)['"]\s*"#
            ).unwrap(),

            express_route: Regex::new(
                r#"(?:app|router)\.(get|post|put|patch|delete|all|use)\(\s*['"`]([^'"`]+)['"`]"#
            ).unwrap(),

            nestjs_controller: Regex::new(
                r#"@Controller\(\s*['"`]([^'"`]*)['"`]\s*\)"#
            ).unwrap(),

            nestjs_method: Regex::new(
                r#"@(Get|Post|Put|Patch|Delete|Options|Head|All)\(\s*(?:['"`]([^'"`]*)['"`])?\s*\)"#
            ).unwrap(),

            nestjs_resolver: Regex::new(
                r#"@(Query|Mutation|Subscription)\(\s*(?:\(\s*\)\s*=>\s*\w+)?\s*\)"#
            ).unwrap(),

            nestjs_message: Regex::new(
                r#"@(MessagePattern|EventPattern|SubscribeMessage)\(\s*['"`]?([^'"`\)]+?)['"`]?\s*\)"#
            ).unwrap(),

            react_router: Regex::new(
                r#"<Route[^>]+path\s*=\s*['"{]([^'"}]+)['"}][^>]*(?:element|component)\s*=\s*\{[<\s]*(\w+)"#
            ).unwrap(),

            laravel_route: Regex::new(
                r#"Route::(get|post|put|patch|delete|any|resource|apiResource)\(\s*['"]([^'"]+)['"]\s*,\s*(?:\[([^,\]]+)::class\s*,\s*['"](\w+)['"]\]|([\w\\]+))"#
            ).unwrap(),

            rails_route: Regex::new(
                r#"(get|post|put|patch|delete|resources?|namespace)\s+['"]([^'"]+)['"](?:[^#\n]*(?:to:|=>\s*)['"]?(\w+#\w+)['"]?)?"#
            ).unwrap(),

            spring_mapping: Regex::new(
                r#"@(GetMapping|PostMapping|PutMapping|PatchMapping|DeleteMapping|RequestMapping)\(\s*(?:value\s*=\s*)?(?:\{?\s*['"]([^'"]+)['"]\s*\}?)"#
            ).unwrap(),

            gin_route: Regex::new(
                r#"(?:\w+)\.(GET|POST|PUT|PATCH|DELETE|Any|Handle)\(\s*['"]([^'"]+)['"]\s*,\s*([\w.]+)"#
            ).unwrap(),

            gorilla_route: Regex::new(
                r#"(?:\w+)\.HandleFunc\(\s*['"]([^'"]+)['"]\s*,\s*([\w.]+)"#
            ).unwrap(),

            axum_route: Regex::new(
                r#"\.route\(\s*['"]([^'"]+)['"]\s*,\s*([\w:]+)\s*\((\w+)\)"#
            ).unwrap(),

            actix_route: Regex::new(
                r#"#\[(get|post|put|patch|delete)\(\s*['"]([^'"]+)['"]\s*\)\]"#
            ).unwrap(),

            rocket_route: Regex::new(
                r#"#\[(get|post|put|patch|delete)\s*=\s*['"]([^'"]+)['"]\]"#
            ).unwrap(),

            aspnet_attr: Regex::new(
                r#"\[(Http(?:Get|Post|Put|Patch|Delete)|Route)\(\s*['"]([^'"]+)['"]\s*\)\]"#
            ).unwrap(),

            vapor_route: Regex::new(
                r#"(?:app|router)\.(get|post|put|patch|delete)\(\s*([^,]+?)\s*,\s*use:\s*(\w+)"#
            ).unwrap(),
        }
    }
}

/// Per-language route extraction. Returns a list of Route structs found in `src`.
pub fn extract_routes(
    src: &str,
    lang: Lang,
    filename: &str,
    rp: &RoutePatterns,
) -> Vec<Route> {
    let mut routes = Vec::new();

    match lang {
        Lang::Python => {
            let is_urls_py = filename.ends_with("urls.py");

            if is_urls_py {
                for (ln, line) in src.lines().enumerate() {
                    if let Some(cap) = rp.django_path.captures(line) {
                        let pattern = cap[1].to_string();
                        let handler = cap[2].to_string();
                        routes.push(Route {
                            framework: "django".into(),
                            pattern,
                            methods: vec!["*".into()],
                            handler,
                            line: ln + 1,
                        });
                    }
                }
            }

            let lines: Vec<&str> = src.lines().collect();
            let mut i = 0;
            while i < lines.len() {
                let line = lines[i].trim();

                if let Some(cap) = rp.flask_route.captures(line) {
                    let pattern = cap[1].to_string();
                    let methods = cap.get(2)
                        .map(|m| m.as_str().split(',').map(|s| s.trim().trim_matches('\'').trim_matches('"').to_string()).filter(|s| !s.is_empty()).collect())
                        .unwrap_or_else(|| vec!["GET".into()]);
                    let handler = next_def_name(&lines, i + 1);
                    routes.push(Route { framework: "flask".into(), pattern, methods, handler, line: i + 1 });
                }

                if let Some(cap) = rp.fastapi_route.captures(line) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].to_string();
                    let handler = next_def_name(&lines, i + 1);
                    routes.push(Route { framework: "fastapi".into(), pattern, methods: vec![method], handler, line: i + 1 });
                }

                i += 1;
            }
        }

        Lang::JavaScript | Lang::TypeScript => {
            let is_react = src.contains("from 'react-router") || src.contains("from \"react-router");
            let is_svelte = filename.ends_with("+page.svelte") || filename.contains("routes/");

            if is_react {
                for (ln, line) in src.lines().enumerate() {
                    if let Some(cap) = rp.react_router.captures(line) {
                        routes.push(Route {
                            framework: "react-router".into(),
                            pattern: cap[1].to_string(),
                            methods: vec!["GET".into()],
                            handler: cap[2].to_string(),
                            line: ln + 1,
                        });
                    }
                }
            }

            if is_svelte {
                let route_path = filename
                    .trim_end_matches("+page.svelte")
                    .trim_end_matches("+page.server.ts")
                    .trim_end_matches("+page.ts");
                routes.push(Route {
                    framework: "sveltekit".into(),
                    pattern: route_path.to_string(),
                    methods: vec!["GET".into()],
                    handler: filename.to_string(),
                    line: 1,
                });
            }

            for (ln, line) in src.lines().enumerate() {
                if let Some(cap) = rp.express_route.captures(line) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].to_string();
                    routes.push(Route {
                        framework: "express".into(),
                        pattern,
                        methods: vec![method],
                        handler: "<inline>".into(),
                        line: ln + 1,
                    });
                }
            }

            let mut controller_prefix = String::new();
            let lines: Vec<&str> = src.lines().collect();
            let mut pending_method: Option<(String, String, usize)> = None;
            for (ln, &line) in lines.iter().enumerate() {
                let trimmed = line.trim();

                if let Some(cap) = rp.nestjs_controller.captures(trimmed) {
                    controller_prefix = cap[1].to_string();
                }

                if let Some(cap) = rp.nestjs_method.captures(trimmed) {
                    let method = cap[1].to_ascii_uppercase();
                    let sub = cap.get(2).map(|m| m.as_str()).unwrap_or("").to_string();
                    pending_method = Some((method, sub, ln + 1));
                } else if let Some((method, sub, dec_line)) = pending_method.take() {
                    let handler_name = extract_ts_fn_name(trimmed);
                    let pattern = if controller_prefix.is_empty() {
                        format!("/{}", sub)
                    } else {
                        format!("/{}/{}", controller_prefix.trim_matches('/'), sub)
                    };
                    if !handler_name.is_empty() {
                        routes.push(Route {
                            framework: "nestjs".into(),
                            pattern,
                            methods: vec![method],
                            handler: handler_name,
                            line: dec_line,
                        });
                    }
                }

                if let Some(cap) = rp.nestjs_resolver.captures(trimmed) {
                    let kind = &cap[1];
                    let handler = extract_ts_fn_name(lines.get(ln + 1).unwrap_or(&""));
                    routes.push(Route {
                        framework: "nestjs-graphql".into(),
                        pattern: format!("@{}", kind),
                        methods: vec!["GRAPHQL".into()],
                        handler,
                        line: ln + 1,
                    });
                }

                if let Some(cap) = rp.nestjs_message.captures(trimmed) {
                    let kind = &cap[1];
                    let pattern = cap[2].trim().to_string();
                    let handler = extract_ts_fn_name(lines.get(ln + 1).unwrap_or(&""));
                    routes.push(Route {
                        framework: "nestjs-microservice".into(),
                        pattern,
                        methods: vec![kind.to_string()],
                        handler,
                        line: ln + 1,
                    });
                }
            }
        }

        Lang::Php => {
            for (ln, line) in src.lines().enumerate() {
                if let Some(cap) = rp.laravel_route.captures(line) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].to_string();
                    let handler = if let (Some(ctrl), Some(action)) = (cap.get(3), cap.get(4)) {
                        format!("{}@{}", ctrl.as_str(), action.as_str())
                    } else {
                        cap.get(5).map(|m| m.as_str().to_string()).unwrap_or("<closure>".into())
                    };
                    routes.push(Route { framework: "laravel".into(), pattern, methods: vec![method], handler, line: ln + 1 });
                }
            }
        }

        Lang::Ruby => {
            for (ln, line) in src.lines().enumerate() {
                if let Some(cap) = rp.rails_route.captures(line) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].to_string();
                    let handler = cap.get(3).map(|m| m.as_str().to_string()).unwrap_or("<inline>".into());
                    routes.push(Route { framework: "rails".into(), pattern, methods: vec![method], handler, line: ln + 1 });
                }
            }
        }

        Lang::Java | Lang::Kotlin => {
            let lines: Vec<&str> = src.lines().collect();
            for (ln, &line) in lines.iter().enumerate() {
                if let Some(cap) = rp.spring_mapping.captures(line.trim()) {
                    let ann = &cap[1];
                    let pattern = cap[2].to_string();
                    let method = match ann {
                        "GetMapping" => "GET",
                        "PostMapping" => "POST",
                        "PutMapping" => "PUT",
                        "PatchMapping" => "PATCH",
                        "DeleteMapping" => "DELETE",
                        _ => "*",
                    };
                    let handler = next_java_fn_name(&lines, ln + 1);
                    routes.push(Route { framework: "spring".into(), pattern, methods: vec![method.into()], handler, line: ln + 1 });
                }
            }
        }

        Lang::Go => {
            for (ln, line) in src.lines().enumerate() {
                if let Some(cap) = rp.gin_route.captures(line) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].to_string();
                    let handler = cap[3].to_string();
                    routes.push(Route { framework: "gin".into(), pattern, methods: vec![method], handler, line: ln + 1 });
                } else if let Some(cap) = rp.gorilla_route.captures(line) {
                    let pattern = cap[1].to_string();
                    let handler = cap[2].to_string();
                    routes.push(Route { framework: "gorilla/mux".into(), pattern, methods: vec!["*".into()], handler, line: ln + 1 });
                }
            }
        }

        Lang::Rust => {
            let lines: Vec<&str> = src.lines().collect();
            for (ln, &line) in lines.iter().enumerate() {
                if let Some(cap) = rp.axum_route.captures(line) {
                    let pattern = cap[1].to_string();
                    let method = cap[2].to_ascii_uppercase();
                    let handler = cap[3].to_string();
                    routes.push(Route { framework: "axum".into(), pattern, methods: vec![method], handler, line: ln + 1 });
                }
                if let Some(cap) = rp.actix_route.captures(line.trim()) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].to_string();
                    let handler = next_rust_fn_name(&lines, ln + 1);
                    routes.push(Route { framework: "actix/rocket".into(), pattern, methods: vec![method], handler, line: ln + 1 });
                }
                if let Some(cap) = rp.rocket_route.captures(line.trim()) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].to_string();
                    let handler = next_rust_fn_name(&lines, ln + 1);
                    routes.push(Route { framework: "rocket".into(), pattern, methods: vec![method], handler, line: ln + 1 });
                }
            }
        }

        Lang::CSharp => {
            let lines: Vec<&str> = src.lines().collect();
            for (ln, &line) in lines.iter().enumerate() {
                if let Some(cap) = rp.aspnet_attr.captures(line.trim()) {
                    let ann = &cap[1];
                    let pattern = cap[2].to_string();
                    let method = match ann {
                        "HttpGet" => "GET",
                        "HttpPost" => "POST",
                        "HttpPut" => "PUT",
                        "HttpPatch" => "PATCH",
                        "HttpDelete" => "DELETE",
                        _ => "*",
                    };
                    let handler = next_csharp_fn_name(&lines, ln + 1);
                    routes.push(Route { framework: "aspnet".into(), pattern, methods: vec![method.into()], handler, line: ln + 1 });
                }
            }
        }

        Lang::Swift => {
            for (ln, line) in src.lines().enumerate() {
                if let Some(cap) = rp.vapor_route.captures(line) {
                    let method = cap[1].to_ascii_uppercase();
                    let pattern = cap[2].split(',')
                        .map(|s| s.trim().trim_matches('"').trim_matches('\''))
                        .collect::<Vec<_>>()
                        .join("/");
                    let handler = cap[3].to_string();
                    routes.push(Route { framework: "vapor".into(), pattern: format!("/{}", pattern), methods: vec![method], handler, line: ln + 1 });
                }
            }
        }

        _ => {}
    }

    routes
}

// ─── HELPER: NEXT FUNCTION NAME ──────────────────────────────────────────────

fn next_def_name(lines: &[&str], from: usize) -> String {
    for i in from..lines.len().min(from + 3) {
        let t = lines[i].trim();
        if t.starts_with("def ") || t.starts_with("async def ") {
            return t.trim_start_matches("async").trim().trim_start_matches("def").trim()
                .split('(').next().unwrap_or("").trim().to_string();
        }
    }
    "<unknown>".into()
}

fn extract_ts_fn_name(line: &str) -> String {
    let t = line.trim().trim_start_matches("async").trim();
    t.split('(').next().unwrap_or("").trim().to_string()
}

fn next_java_fn_name(lines: &[&str], from: usize) -> String {
    for i in from..lines.len().min(from + 4) {
        let t = lines[i].trim();
        if t.starts_with('@') { continue; }
        if let Some(pos) = t.find('(') {
            let before = &t[..pos];
            if let Some(name) = before.split_whitespace().last() {
                return name.to_string();
            }
        }
    }
    "<unknown>".into()
}

fn next_rust_fn_name(lines: &[&str], from: usize) -> String {
    for i in from..lines.len().min(from + 3) {
        let t = lines[i].trim();
        if t.starts_with("pub async fn") || t.starts_with("pub fn") || t.starts_with("async fn") || t.starts_with("fn ") {
            return t.trim_start_matches("pub").trim().trim_start_matches("async").trim()
                .trim_start_matches("fn").trim()
                .split('(').next().unwrap_or("").trim().to_string();
        }
    }
    "<unknown>".into()
}

fn next_csharp_fn_name(lines: &[&str], from: usize) -> String {
    for i in from..lines.len().min(from + 4) {
        let t = lines[i].trim();
        if t.starts_with('[') { continue; }
        if let Some(pos) = t.find('(') {
            let before = &t[..pos];
            if let Some(name) = before.split_whitespace().last() {
                return name.to_string();
            }
        }
    }
    "<unknown>".into()
}
