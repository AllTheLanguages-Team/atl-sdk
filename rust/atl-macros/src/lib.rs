// Procedural macros for the AllTheLanguages Rust SDK: #[atl::class], #[atl::server],
// #[atl::client] and #[derive(atl::Message)].
// Copyright (c) 2026 The ATL Team.

use proc_macro::{Delimiter, Spacing, TokenStream, TokenTree};

// Helpers

fn error(msg: &str) -> TokenStream {
    format!("::core::compile_error!({:?});", msg).parse().unwrap()
}

fn is_ident(t: &TokenTree, name: &str) -> bool {
    matches!(t, TokenTree::Ident(i) if i.to_string() == name)
}
fn is_punct(t: &TokenTree, c: char) -> bool {
    matches!(t, TokenTree::Punct(p) if p.as_char() == c)
}

/// on_interact -> onInteract.
fn camel(s: &str) -> String {
    let mut out = String::new();
    for (i, w) in s.split('_').filter(|w| !w.is_empty()).enumerate() {
        if i == 0 {
            out.push_str(w);
        } else {
            let mut c = w.chars();
            if let Some(f) = c.next() {
                out.extend(f.to_uppercase());
                out.push_str(c.as_str());
            }
        }
    }
    out
}
/// get_height_at -> GetHeightAt.
fn pascal(s: &str) -> String {
    let mut out = String::new();
    for w in s.split('_').filter(|w| !w.is_empty()) {
        let mut c = w.chars();
        if let Some(f) = c.next() {
            out.extend(f.to_uppercase());
            out.push_str(c.as_str());
        }
    }
    out
}

/// What the attribute's impl block says.
struct ImplInfo {
    trait_path: String,
    trait_name: String,
    self_ty: String,
    type_name: String,
    fns: Vec<String>,
}

fn parse_impl(item: &TokenStream) -> Result<ImplInfo, String> {
    let toks: Vec<TokenTree> = item.clone().into_iter().collect();
    let Some(impl_at) = toks.iter().position(|t| is_ident(t, "impl")) else {
        return Err("expected `impl Trait for Type { ... }`".into());
    };
    let mut i = impl_at + 1;
    if toks.get(i).is_some_and(|t| is_punct(t, '<')) {
        return Err("script classes can't be generic".into());
    }
    let Some(for_at) = toks[i..].iter().position(|t| is_ident(t, "for")).map(|p| p + i) else {
        return Err("expected `impl Trait for Type { ... }`".into());
    };
    let trait_toks: TokenStream = toks[i..for_at].iter().cloned().collect();
    let trait_name = toks[i..for_at]
        .iter()
        .rev()
        .find_map(|t| match t {
            TokenTree::Ident(id) => Some(id.to_string()),
            _ => None,
        })
        .ok_or("missing trait name")?;
    i = for_at + 1;
    let Some(body_at) =
        toks[i..].iter().position(|t| matches!(t, TokenTree::Group(g) if g.delimiter() == Delimiter::Brace)).map(|p| p + i)
    else {
        return Err("expected an impl body".into());
    };
    let ty_toks: TokenStream = toks[i..body_at].iter().cloned().collect();
    let type_name = toks[i..body_at]
        .iter()
        .rev()
        .find_map(|t| match t {
            TokenTree::Ident(id) => Some(id.to_string()),
            _ => None,
        })
        .ok_or("missing type name")?;
    let TokenTree::Group(body) = &toks[body_at] else { unreachable!() };
    let body: Vec<TokenTree> = body.stream().into_iter().collect();
    let mut fns = Vec::new();
    for w in body.windows(2) {
        if is_ident(&w[0], "fn") {
            if let TokenTree::Ident(name) = &w[1] {
                fns.push(name.to_string());
            }
        }
    }
    Ok(ImplInfo {
        trait_path: trait_toks.to_string(),
        trait_name,
        self_ty: ty_toks.to_string(),
        type_name,
        fns,
    })
}

/// The attribute's arguments: an optional class name, name = "...", methods(...) and on(...).
#[derive(Default)]
struct Args {
    first: Option<String>,
    name: Option<String>,
    methods: Vec<String>,
    on: Vec<String>,
}

fn unquote(lit: &str) -> Option<String> {
    let s = lit.strip_prefix('"')?.strip_suffix('"')?;
    Some(s.replace("\\\"", "\"").replace("\\\\", "\\"))
}

fn parse_args(attr: TokenStream) -> Result<Args, String> {
    let toks: Vec<TokenTree> = attr.into_iter().collect();
    let mut a = Args::default();
    let mut i = 0;
    while i < toks.len() {
        match &toks[i] {
            TokenTree::Literal(l) if i == 0 => {
                a.first = Some(unquote(&l.to_string()).ok_or("expected a string literal")?);
                i += 1;
            }
            TokenTree::Ident(id) => {
                let key = id.to_string();
                match toks.get(i + 1) {
                    Some(t) if is_punct(t, '=') => {
                        let Some(TokenTree::Literal(l)) = toks.get(i + 2) else {
                            return Err(format!("`{} = ` takes a string", key));
                        };
                        let v = unquote(&l.to_string()).ok_or("expected a string literal")?;
                        match key.as_str() {
                            "name" => a.name = Some(v),
                            _ => return Err(format!("unknown argument `{}`", key)),
                        }
                        i += 3;
                    }
                    Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
                        let names: Vec<String> = g
                            .stream()
                            .into_iter()
                            .filter_map(|t| match t {
                                TokenTree::Ident(id) => Some(id.to_string()),
                                _ => None,
                            })
                            .collect();
                        match key.as_str() {
                            "methods" => a.methods.extend(names),
                            "on" => a.on.extend(names),
                            _ => return Err(format!("unknown argument `{}(...)`", key)),
                        }
                        i += 2;
                    }
                    _ => return Err(format!("unexpected `{}`", key)),
                }
            }
            t if is_punct(t, ',') => i += 1,
            t => return Err(format!("unexpected `{}`", t)),
        }
    }
    Ok(a)
}

/// Accessors and helpers on the script traits, which aren't game callbacks.
const NOT_CALLBACKS: &[&str] = &[
    "this", "network", "data", "storage", "call_base", "shape", "interactable", "tool", "owner", "is_local",
    "is_equipped", "character", "harvestable", "unit", "player", "world", "scriptable_object", "params",
    "bind_chat_command", "save_state", "load_state",
];

/// Wraps the registration code so it runs from the module's _initialize.
fn registration(item: TokenStream, body: String) -> TokenStream {
    let reg = format!(
        "#[doc(hidden)] const _: () = {{
            extern \"C\" fn __atl_register() {{ {body} }}
            #[used]
            #[link_section = \".init_array\"]
            static __ATL_REGISTER: extern \"C\" fn() = __atl_register;
        }};"
    );
    let mut out = item;
    out.extend(reg.parse::<TokenStream>().unwrap());
    out
}

// #[class]

/// Registers the impl's type as a script class under its own name (or name = "..."), so Lua
/// can ask for it with scriptClass. methods(a, b) adds custom methods.
#[proc_macro_attribute]
pub fn class(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = match parse_args(attr) {
        Ok(a) => a,
        Err(e) => return error(&format!("#[atl::class]: {}", e)),
    };
    let info = match parse_impl(&item) {
        Ok(i) => i,
        Err(e) => return error(&format!("#[atl::class]: {}", e)),
    };
    if matches!(info.trait_name.as_str(), "ServerShapeClass" | "ClientShapeClass") {
        return error(&format!(
            "#[atl::class]: {} is one half of a split class; register it with #[atl::server(\"Name\")] / #[atl::client(\"Name\")]",
            info.type_name
        ));
    }
    let name = args.name.or(args.first).unwrap_or_else(|| info.type_name.clone());
    let terrain = info.trait_name == "TerrainScript";
    let (ty, tr) = (&info.self_ty, &info.trait_path);
    let mut body = format!("::atl::script::ClassBuilder::<{ty}>::new({name:?})");
    for f in &info.fns {
        if NOT_CALLBACKS.contains(&f.as_str()) {
            continue;
        }
        if f == "client_on_destroy" {
            body += &format!(".client_destroy(<{ty} as {tr}>::{f})");
            continue;
        }
        let lua = if terrain {
            pascal(f)
        } else if let Some(rest) = f.strip_prefix("server_") {
            format!("server_{}", camel(rest))
        } else if let Some(rest) = f.strip_prefix("client_") {
            format!("client_{}", camel(rest))
        } else {
            continue;
        };
        body += &format!(".callback({lua:?}, <{ty} as {tr}>::{f})");
    }
    for m in &args.methods {
        body += &format!(".method({m:?}, <{ty}>::{m})");
    }
    if terrain {
        body += ".terrain()";
    }
    body += ".register();";
    registration(item, body)
}

// #[server] / #[client]

fn side(attr: TokenStream, item: TokenStream, server: bool) -> TokenStream {
    let which = if server { "server" } else { "client" };
    let args = match parse_args(attr) {
        Ok(a) => a,
        Err(e) => return error(&format!("#[atl::{}]: {}", which, e)),
    };
    let info = match parse_impl(&item) {
        Ok(i) => i,
        Err(e) => return error(&format!("#[atl::{}]: {}", which, e)),
    };
    let expected = if server { "ServerShapeClass" } else { "ClientShapeClass" };
    if info.trait_name != expected {
        return error(&format!("#[atl::{}] goes on `impl {} for {}`", which, expected, info.type_name));
    }
    let Some(class) = args.name.or(args.first) else {
        return error(&format!("#[atl::{}(\"ClassName\")]: name the game-side class this half belongs to", which));
    };
    let (ty, tr) = (&info.self_ty, &info.trait_path);
    let builder = if server { "ServerBuilder" } else { "ClientBuilder" };
    let mut body = format!("::atl::script::{builder}::<{ty}>::new({class:?}, {:?})", info.type_name);
    for f in &info.fns {
        if NOT_CALLBACKS.contains(&f.as_str()) {
            continue;
        }
        if f.starts_with("server_") || f.starts_with("client_") {
            return error(&format!(
                "{}: split-half callbacks drop the prefix (write `{}`)",
                f,
                f.split_once('_').map(|x| x.1).unwrap_or(f)
            ));
        }
        if !server && f == "on_destroy" {
            body += &format!(".client_destroy(<{ty} as {tr}>::{f})");
        } else if !server && f == "on_client_data_update" {
            body += &format!(".client_data(<{ty} as {tr}>::{f})");
        } else {
            body += &format!(".callback({:?}, <{ty} as {tr}>::{f})", format!("{}_{}", which, camel(f)));
        }
    }
    for m in &args.methods {
        body += &format!(".method({m:?}, <{ty}>::{m})");
    }
    for h in &args.on {
        body += &format!(".on(<{ty}>::{h})");
    }
    body += ".register();";
    registration(item, body)
}

/// Registers the impl's type as the server half of split class "Name" (see
/// ServerShapeClass). Each half may be in its own file. on(...) adds typed-message
/// handlers, methods(...) custom methods.
#[proc_macro_attribute]
pub fn server(attr: TokenStream, item: TokenStream) -> TokenStream {
    side(attr, item, true)
}

/// Registers the impl's type as the client half of split class "Name" (see
/// ClientShapeClass). Each half may be in its own file. on(...) adds typed-message
/// handlers, methods(...) custom methods.
#[proc_macro_attribute]
pub fn client(attr: TokenStream, item: TokenStream) -> TokenStream {
    side(attr, item, false)
}

// #[derive(Message)]

/// Plain structs and field-less enums as typed messages: each field is encoded in
/// declaration order, and the schema hashes the type's name and every field's type. Enums
/// travel as their #[repr] integer (i32 by default).
#[proc_macro_derive(Message)]
pub fn derive_message(item: TokenStream) -> TokenStream {
    match derive(item) {
        Ok(s) => s.parse().unwrap(),
        Err(e) => error(&format!("#[derive(Message)]: {}", e)),
    }
}

/// Splits tokens at commas outside <...>.
fn split_commas(toks: Vec<TokenTree>) -> Vec<Vec<TokenTree>> {
    let mut out = vec![Vec::new()];
    let mut angle = 0i32;
    let mut prev_dash = false;
    for t in toks {
        match &t {
            TokenTree::Punct(p) if p.as_char() == '<' => angle += 1,
            TokenTree::Punct(p) if p.as_char() == '>' && !prev_dash => angle -= 1,
            TokenTree::Punct(p) if p.as_char() == ',' && angle == 0 => {
                out.push(Vec::new());
                prev_dash = false;
                continue;
            }
            _ => {}
        }
        prev_dash = matches!(&t, TokenTree::Punct(p) if p.as_char() == '-' && p.spacing() == Spacing::Joint);
        out.last_mut().unwrap().push(t);
    }
    out.retain(|v| !v.is_empty());
    out
}

/// Drops leading attributes and visibility.
fn strip_attrs_vis(mut toks: &[TokenTree]) -> &[TokenTree] {
    loop {
        if toks.len() >= 2 && is_punct(&toks[0], '#') && matches!(&toks[1], TokenTree::Group(_)) {
            toks = &toks[2..];
        } else if !toks.is_empty() && is_ident(&toks[0], "pub") {
            toks = &toks[1..];
            if matches!(toks.first(), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis) {
                toks = &toks[1..];
            }
        } else {
            return toks;
        }
    }
}

fn stream(toks: &[TokenTree]) -> String {
    toks.iter().cloned().collect::<TokenStream>().to_string()
}

fn derive(item: TokenStream) -> Result<String, String> {
    let toks: Vec<TokenTree> = item.into_iter().collect();
    // #[repr(...)] on an enum picks the integer it travels as.
    let mut repr = String::from("i32");
    for w in toks.windows(2) {
        if is_punct(&w[0], '#') {
            if let TokenTree::Group(g) = &w[1] {
                let inner: Vec<TokenTree> = g.stream().into_iter().collect();
                if inner.first().is_some_and(|t| is_ident(t, "repr")) {
                    if let Some(TokenTree::Group(r)) = inner.get(1) {
                        let r = r.stream().to_string();
                        if matches!(r.as_str(), "u8" | "i8" | "u16" | "i16" | "u32" | "i32" | "u64" | "i64") {
                            repr = r;
                        }
                    }
                }
            }
        }
    }
    let rest = strip_attrs_vis(&toks);
    let (kind, rest) = match rest.first() {
        Some(t) if is_ident(t, "struct") => ("struct", &rest[1..]),
        Some(t) if is_ident(t, "enum") => ("enum", &rest[1..]),
        _ => return Err("expected a struct or an enum".into()),
    };
    let Some(TokenTree::Ident(name)) = rest.first() else { return Err("expected a name".into()) };
    let name = name.to_string();
    if rest.get(1).is_some_and(|t| is_punct(t, '<')) {
        return Err(format!("{} can't be generic: a message's layout must be fixed", name));
    }
    let body = rest.get(1);
    let w = "::atl::wire";
    if kind == "enum" {
        let Some(TokenTree::Group(g)) = body else { return Err("expected enum variants".into()) };
        let mut variants = Vec::new();
        for v in split_commas(g.stream().into_iter().collect()) {
            let v = strip_attrs_vis(&v);
            let Some(TokenTree::Ident(id)) = v.first() else { continue };
            if matches!(v.get(1), Some(TokenTree::Group(_))) {
                return Err(format!("{}::{} has fields; message enums are field-less", name, id));
            }
            variants.push(id.to_string());
        }
        if variants.is_empty() {
            return Err(format!("{} has no variants", name));
        }
        let write_arms: String = variants.iter().map(|v| format!("Self::{v} => Self::{v} as {repr},")).collect();
        let read_arms: String =
            variants.iter().map(|v| format!("if v == Self::{v} as {repr} {{ return Self::{v}; }}")).collect();
        return Ok(format!(
            "impl {w}::Codec for {name} {{
                fn write(&self, w: &mut {w}::Writer) {{
                    let v: {repr} = match self {{ {write_arms} }};
                    {w}::Codec::write(&v, w);
                }}
                fn read(r: &mut {w}::Reader) -> Self {{
                    let v = <{repr} as {w}::Codec>::read(r);
                    {read_arms}
                    r.fail();
                    Self::{first}
                }}
                fn schema() -> u32 {{ {w}::mix({w}::fnv(\"enum\"), <{repr} as {w}::Codec>::schema()) }}
            }}
            impl {w}::Message for {name} {{}}",
            first = variants[0]
        ));
    }
    // A struct: named fields, tuple fields, or none.
    let mut writes = String::new();
    let mut schema = String::new();
    let construct = match body {
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Brace => {
            let mut fields = String::new();
            for f in split_commas(g.stream().into_iter().collect()) {
                let f = strip_attrs_vis(&f);
                let Some(TokenTree::Ident(fname)) = f.first() else { continue };
                if !f.get(1).is_some_and(|t| is_punct(t, ':')) {
                    return Err(format!("can't read field `{}`", fname));
                }
                let ty = stream(&f[2..]);
                writes += &format!("{w}::Codec::write(&self.{fname}, w);");
                schema += &format!("h = {w}::mix(h, <{ty} as {w}::Codec>::schema());");
                fields += &format!("{fname}: <{ty} as {w}::Codec>::read(r),");
            }
            format!("{name} {{ {fields} }}")
        }
        Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis => {
            let mut fields = String::new();
            for (i, f) in split_commas(g.stream().into_iter().collect()).iter().enumerate() {
                let ty = stream(strip_attrs_vis(f));
                writes += &format!("{w}::Codec::write(&self.{i}, w);");
                schema += &format!("h = {w}::mix(h, <{ty} as {w}::Codec>::schema());");
                fields += &format!("<{ty} as {w}::Codec>::read(r),");
            }
            format!("{name}({fields})")
        }
        _ => name.clone(),
    };
    Ok(format!(
        "impl {w}::Codec for {name} {{
            #[allow(unused_variables)]
            fn write(&self, w: &mut {w}::Writer) {{ {writes} }}
            #[allow(unused_variables)]
            fn read(r: &mut {w}::Reader) -> Self {{ {construct} }}
            fn schema() -> u32 {{
                #[allow(unused_mut)]
                let mut h = {w}::fnv({w}::type_name::<Self>());
                {schema}
                h
            }}
        }}
        impl {w}::Message for {name} {{}}"
    ))
}

