use crate::models::TotpCodeView;
use std::time::{SystemTime, UNIX_EPOCH};

/// Minimal, dependency-free RFC 3174 SHA-1 for RFC 6238 TOTP.
fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h0: u32 = 0x67452301;
    let mut h1: u32 = 0xEFCDAB89;
    let mut h2: u32 = 0x98BADCFE;
    let mut h3: u32 = 0x10325476;
    let mut h4: u32 = 0xC3D2E1F0;

    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) = (h0, h1, h2, h3, h4);
        for i in 0..80 {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                _ => (b ^ c ^ d, 0xCA62C1D6u32),
            };
            let temp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(w[i]);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = temp;
        }
        h0 = h0.wrapping_add(a);
        h1 = h1.wrapping_add(b);
        h2 = h2.wrapping_add(c);
        h3 = h3.wrapping_add(d);
        h4 = h4.wrapping_add(e);
    }

    let mut out = [0u8; 20];
    for (i, word) in [h0, h1, h2, h3, h4].iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

/// RFC 2104 HMAC-SHA1.
fn hmac_sha1(key: &[u8], msg: &[u8]) -> [u8; 20] {
    let mut k_pad = [0u8; 64];
    if key.len() > 64 {
        let hashed = sha1(key);
        k_pad[..20].copy_from_slice(&hashed);
    } else {
        k_pad[..key.len()].copy_from_slice(key);
    }
    let mut ipad = [0u8; 64];
    let mut opad = [0u8; 64];
    for i in 0..64 {
        ipad[i] = k_pad[i] ^ 0x36;
        opad[i] = k_pad[i] ^ 0x5c;
    }
    let mut inner = Vec::with_capacity(64 + msg.len());
    inner.extend_from_slice(&ipad);
    inner.extend_from_slice(msg);
    let inner_hash = sha1(&inner);

    let mut outer = Vec::with_capacity(64 + 20);
    outer.extend_from_slice(&opad);
    outer.extend_from_slice(&inner_hash);
    sha1(&outer)
}

/// RFC 4648 Base32 decoder (ignores spaces, dashes, padding, case).
pub fn decode_base32(input: &str) -> Result<Vec<u8>, String> {
    let mut buffer: u32 = 0;
    let mut bits_left = 0;
    let mut out = Vec::new();
    for ch in input.chars() {
        if ch.is_whitespace() || ch == '-' || ch == '=' {
            continue;
        }
        let val = match ch.to_ascii_uppercase() {
            'A'..='Z' => (ch.to_ascii_uppercase() as u8) - b'A',
            '2'..='7' => (ch as u8) - b'2' + 26,
            _ => return Err(format!("Invalid Base32 character: '{ch}'")),
        };
        buffer = (buffer << 5) | (val as u32);
        bits_left += 5;
        if bits_left >= 8 {
            bits_left -= 8;
            out.push(((buffer >> bits_left) & 0xFF) as u8);
        }
    }
    if out.is_empty() {
        return Err("Secret key is empty".into());
    }
    Ok(out)
}

/// Generates a 6-digit RFC 6238 TOTP code at unix_secs with 30s period.
pub fn generate_totp_at(secret_b32: &str, unix_secs: u64, digits: u32) -> Result<(String, u8), String> {
    let key = decode_base32(secret_b32)?;
    let step = unix_secs / 30;
    let remaining = (30 - (unix_secs % 30)) as u8;
    let hash = hmac_sha1(&key, &step.to_be_bytes());
    let offset = (hash[19] & 0x0F) as usize;
    let bin = ((hash[offset] as u32 & 0x7F) << 24)
        | ((hash[offset + 1] as u32) << 16)
        | ((hash[offset + 2] as u32) << 8)
        | (hash[offset + 3] as u32);
    let mod_val = 10u32.pow(digits.clamp(6, 8));
    let code_num = bin % mod_val;
    let formatted = if digits == 6 {
        let s = format!("{code_num:06}");
        format!("{} {}", &s[..3], &s[3..])
    } else {
        format!("{code_num:0width$}", width = digits as usize)
    };
    Ok((formatted, remaining))
}

pub fn generate_totp_now(id: &str, issuer: &str, label: &str, secret_b32: &str) -> Result<TotpCodeView, String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let (code, seconds_remaining) = generate_totp_at(secret_b32, now, 6)?;
    Ok(TotpCodeView {
        id: id.to_string(),
        issuer: issuer.to_string(),
        label: label.to_string(),
        code,
        seconds_remaining,
        period: 30,
    })
}

/// Parses either a raw Base32 secret OR an `otpauth://totp/Issuer:Label?secret=XXXX&issuer=YYYY` URI.
pub fn parse_totp_input(issuer_hint: &str, label_hint: &str, raw_input: &str) -> Result<(String, String, String), String> {
    let s = raw_input.trim();
    if s.to_lowercase().starts_with("otpauth://") {
        let (path_part, query_part) = s
            .split_once('?')
            .ok_or_else(|| "Invalid otpauth URI (missing query parameters)".to_string())?;
        let mut secret = String::new();
        let mut issuer = issuer_hint.trim().to_string();
        for kv in query_part.split('&') {
            if let Some((k, v)) = kv.split_once('=') {
                match k.to_lowercase().as_str() {
                    "secret" => secret = v.trim().to_string(),
                    "issuer" => {
                        if issuer.is_empty() {
                            issuer = percent_decode(v);
                        }
                    }
                    _ => {}
                }
            }
        }
        let raw_label = path_part
            .rsplit('/')
            .next()
            .map(percent_decode)
            .unwrap_or_default();
        let (iss_from_lbl, acct) = if let Some((i, a)) = raw_label.split_once(':') {
            (i.trim().to_string(), a.trim().to_string())
        } else {
            (String::new(), raw_label.trim().to_string())
        };
        if issuer.is_empty() {
            issuer = if !iss_from_lbl.is_empty() { iss_from_lbl } else { "Account".into() };
        }
        let label = if !label_hint.trim().is_empty() {
            label_hint.trim().to_string()
        } else if !acct.is_empty() {
            acct
        } else {
            issuer.clone()
        };
        // Validate Base32
        decode_base32(&secret)?;
        return Ok((issuer, label, secret.to_ascii_uppercase()));
    }

    let cleaned = s.replace([' ', '-'], "").to_ascii_uppercase();
    decode_base32(&cleaned)?;
    let issuer = if issuer_hint.trim().is_empty() {
        "Authenticator".into()
    } else {
        issuer_hint.trim().to_string()
    };
    let label = if label_hint.trim().is_empty() {
        issuer.clone()
    } else {
        label_hint.trim().to_string()
    };
    Ok((issuer, label, cleaned))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(hex) = std::str::from_utf8(&bytes[i + 1..i + 3]) {
                if let Ok(v) = u8::from_str_radix(hex, 16) {
                    out.push(v);
                    i += 3;
                    continue;
                }
            }
        }
        out.push(if bytes[i] == b'+' { b' ' } else { bytes[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_rfc6238_sha1_test_vector() {
        // Official RFC 6238 Appendix B secret "12345678901234567890" in Base32
        let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
        let (code, rem) = generate_totp_at(secret, 59, 6).unwrap();
        assert_eq!(code, "287 082");
        assert_eq!(rem, 1);

        let (code2, _) = generate_totp_at(secret, 1111111109, 6).unwrap();
        assert_eq!(code2, "081 804");
    }

    #[test]
    fn parses_otpauth_uri() {
        let uri = "otpauth://totp/GitHub:alice%40example.com?secret=JBSWY3DPEHPK3PXP&issuer=GitHub";
        let (iss, lbl, sec) = parse_totp_input("", "", uri).unwrap();
        assert_eq!(iss, "GitHub");
        assert_eq!(lbl, "alice@example.com");
        assert_eq!(sec, "JBSWY3DPEHPK3PXP");
    }
}
