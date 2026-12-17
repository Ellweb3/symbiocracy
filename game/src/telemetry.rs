//! Anonymous gameplay events (opt-in, see `docs/telemetry.md`).
//!
//! Each event is one small JSON object handed to the page through `env.symb_log`. The page sends
//! it only if the player agreed. Events describe moves and the model state at that moment —
//! never anything about the person.

pub enum V<'a> {
    I(i64),
    F(f64),
    B(bool),
    S(&'a str),
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "env")]
unsafe extern "C" {
    fn symb_log(ptr: *const u8, len: u32);
}

fn escape(s: &str, out: &mut String) {
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            c if (c as u32) < 0x20 => out.push(' '),
            c => out.push(c),
        }
    }
}

/// Log event `name` with `fields`; `ch` is the chapter (1-based).
pub fn log(ch: usize, name: &str, fields: &[(&str, V)]) {
    let mut s = String::with_capacity(96);
    s.push_str("{\"e\":\"");
    escape(name, &mut s);
    s.push_str(&format!("\",\"ch\":{ch}"));
    for (k, v) in fields {
        s.push_str(",\"");
        escape(k, &mut s);
        s.push_str("\":");
        match v {
            V::I(i) => s.push_str(&i.to_string()),
            V::F(f) if f.is_finite() => s.push_str(&format!("{f:.4}")),
            V::F(_) => s.push_str("null"),
            V::B(b) => s.push_str(if *b { "true" } else { "false" }),
            V::S(t) => {
                s.push('"');
                escape(t, &mut s);
                s.push('"');
            }
        }
    }
    s.push('}');
    send(&s);
}

#[cfg(target_arch = "wasm32")]
fn send(s: &str) {
    // SAFETY: the page reads `len` bytes of UTF-8 from our linear memory synchronously.
    unsafe { symb_log(s.as_ptr(), s.len() as u32) }
}

#[cfg(not(target_arch = "wasm32"))]
fn send(s: &str) {
    if std::env::var_os("SYMB_LOG").is_some() {
        eprintln!("{s}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes() {
        let mut s = String::new();
        escape("a\"b\\c\n", &mut s);
        assert_eq!(s, "a\\\"b\\\\c ");
    }
}
