//! Puts the compiled viewer into its page: `bundle-web <seefi_web.wasm> <out.html>`.

#![forbid(unsafe_code)]

use std::process::ExitCode;

const PAGE: &str = include_str!("../../page.html");
const SLOT: &str = "@WASM_BASE64@";
const VERSION_SLOT: &str = "@VERSION@";

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let byte = |i: usize| u32::from(chunk.get(i).copied().unwrap_or(0));
        let word = byte(0) << 16 | byte(1) << 8 | byte(2);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(ALPHABET[(word >> (18 - 6 * i)) as usize & 63]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn bundle(args: &[String]) -> Result<String, String> {
    let [wasm, out] = args else {
        return Err("usage: bundle-web <seefi_web.wasm> <out.html>".to_owned());
    };
    let bytes = std::fs::read(wasm).map_err(|e| format!("{wasm}: {e}"))?;
    if !bytes.starts_with(b"\0asm") {
        return Err(format!("{wasm} is not a WebAssembly file"));
    }
    if PAGE.matches(SLOT).count() != 1 {
        return Err("page.html needs exactly one place for the program".to_owned());
    }
    let html = PAGE
        .replace(VERSION_SLOT, env!("CARGO_PKG_VERSION"))
        .replace(SLOT, &base64(&bytes));
    std::fs::write(out, &html).map_err(|e| format!("{out}: {e}"))?;
    Ok(format!("wrote {out} ({} kB)", html.len() / 1_000))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match bundle(&args) {
        Ok(done) => {
            println!("{done}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::base64;

    #[test]
    fn base64_matches_known_values() {
        for (plain, coded) in [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foobar", "Zm9vYmFy"),
        ] {
            assert_eq!(base64(plain.as_bytes()), coded);
        }
        assert_eq!(base64(&[0xFB, 0xFF]), "+/8=");
    }
}
