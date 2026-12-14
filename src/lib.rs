use std::env;

pub mod prelude;

pub trait CharExt {
    fn is_indentation(&self) -> bool;
}

impl CharExt for char {
    fn is_indentation(&self) -> bool {
        *self == ' ' || *self == '\t'
    }
}

pub fn alias_boundary_left(delimiter: &str) -> &str {
    match delimiter {
        "b" => "(",
        "B" => "{",
        "t" => "<",
        "s" => "[",
        "p" => "|",
        "b→" => ")",
        "B→" => "}",
        "t→" => ">",
        "s→" => "]",
        "backtick" => "`",
        "doublequote" => "\"",
        "singlequote" => "'",
        "triple-backtick" => "```",
        "triple-doublequote" => r#"""""#,
        "triple-singlequote" => "'''",
        other => other,
    }
}

pub fn boundary_left_to_right(delimiter: &str) -> &str {
    match delimiter {
        "(" => ")",
        "{" => "}",
        "<" => ">",
        "[" => "]",
        ")" => "(",
        "}" => "{",
        ">" => "<",
        "]" => "[",
        "begin" => "end",
        other => other,
    }
}

// pub fn expand_home(path: &str) -> PathBuf {
//     let path = PathBuf::from(path);
//     let mut components = path.components();
//     let mut pathbuf = PathBuf::new();
//     if let Some(first) = components.next() {
//         if first == Component::Normal(OsStr::new("~")) {
//             pathbuf.push("/");
//             pathbuf.push("home");
//             pathbuf.push(env::var("USER").unwrap());
//         } else {
//             pathbuf.push(first.as_os_str());
//         }
//         components.for_each(|component| {
//             pathbuf.push(component.as_os_str());
//         });
//     }
//     pathbuf
// }

pub fn expand_home(path: &str) -> String {
    let mut buf = String::new();
    if let Some(stripped) = path.strip_prefix('~') {
        buf.push_str("/home/");
        buf.push_str(&env::var("USER").unwrap());
        buf.push_str(stripped);
    } else {
        buf.push_str(path);
    }
    buf
}
