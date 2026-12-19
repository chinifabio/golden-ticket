const URL_SAFE_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

pub fn generate_ticket_id() -> Result<String, getrandom::Error> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes)?;
    Ok(encode_base64url_nopad(&bytes))
}

fn encode_base64url_nopad(input: &[u8]) -> String {
    let mut out = String::with_capacity((input.len() * 4).div_ceil(3));
    let mut chunks = input.chunks_exact(3);

    for chunk in &mut chunks {
        let n = ((chunk[0] as u32) << 16) | ((chunk[1] as u32) << 8) | (chunk[2] as u32);
        out.push(URL_SAFE_ALPHABET[((n >> 18) & 0x3f) as usize] as char);
        out.push(URL_SAFE_ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        out.push(URL_SAFE_ALPHABET[((n >> 6) & 0x3f) as usize] as char);
        out.push(URL_SAFE_ALPHABET[(n & 0x3f) as usize] as char);
    }

    match chunks.remainder() {
        [a] => {
            let n = (*a as u32) << 16;
            out.push(URL_SAFE_ALPHABET[((n >> 18) & 0x3f) as usize] as char);
            out.push(URL_SAFE_ALPHABET[((n >> 12) & 0x3f) as usize] as char);
        }
        [a, b] => {
            let n = ((*a as u32) << 16) | ((*b as u32) << 8);
            out.push(URL_SAFE_ALPHABET[((n >> 18) & 0x3f) as usize] as char);
            out.push(URL_SAFE_ALPHABET[((n >> 12) & 0x3f) as usize] as char);
            out.push(URL_SAFE_ALPHABET[((n >> 6) & 0x3f) as usize] as char);
        }
        _ => {}
    }

    out
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn generates_22_char_urlsafe_unique_tokens() {
        let mut seen = HashSet::new();
        for _ in 0..100 {
            let token = generate_ticket_id().expect("getrandom failed");
            assert_eq!(token.len(), 22);
            assert!(token
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_'));
            assert!(seen.insert(token), "duplicate token generated");
        }
    }
}
