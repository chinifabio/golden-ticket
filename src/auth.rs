use axum::{
    extract::{Request, State},
    http::{header, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::i18n;
use crate::routes::AppState;

const ADMIN_USERNAME: &str = "admin";
const WWW_AUTHENTICATE_VALUE: &str = "Basic realm=\"Ticket Admin\", charset=\"UTF-8\"";

pub async fn require_admin_auth(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let authorized = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|hdr| verify_basic_auth(hdr, ADMIN_USERNAME, &state.config.admin_password));

    if authorized {
        next.run(req).await
    } else {
        let lang = i18n::resolve_lang(req.headers());
        (
            StatusCode::UNAUTHORIZED,
            [(
                header::WWW_AUTHENTICATE,
                HeaderValue::from_static(WWW_AUTHENTICATE_VALUE),
            )],
            lang.unauthorized(),
        )
            .into_response()
    }
}

fn verify_basic_auth(header_value: &str, expected_user: &str, expected_pass: &str) -> bool {
    let Some(b64) = header_value.strip_prefix("Basic ") else {
        return false;
    };
    let Some(decoded) = decode_base64(b64.trim()) else {
        return false;
    };
    let Ok(creds) = std::str::from_utf8(&decoded) else {
        return false;
    };
    let Some((user, pass)) = creds.split_once(':') else {
        return false;
    };

    let user_ok = constant_time_eq(user.as_bytes(), expected_user.as_bytes());
    let pass_ok = constant_time_eq(pass.as_bytes(), expected_pass.as_bytes());
    user_ok && pass_ok
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    let max_len = a.len().max(b.len());
    let mut diff = a.len() ^ b.len();
    for i in 0..max_len {
        let ba = a.get(i).copied().unwrap_or(0);
        let bb = b.get(i).copied().unwrap_or(0);
        diff |= (ba ^ bb) as usize;
    }
    diff == 0
}

fn decode_base64(input: &str) -> Option<Vec<u8>> {
    let bytes = input.as_bytes();
    if bytes.is_empty() || !bytes.len().is_multiple_of(4) {
        return None;
    }

    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for (chunk_idx, chunk) in bytes.chunks_exact(4).enumerate() {
        let is_last = chunk_idx + 1 == bytes.len() / 4;

        let a = b64_val(chunk[0])?;
        let b = b64_val(chunk[1])?;
        out.push((a << 2) | (b >> 4));

        match chunk[2] {
            b'=' => {
                if !is_last || chunk[3] != b'=' {
                    return None;
                }
                continue;
            }
            c2 => {
                let c = b64_val(c2)?;
                out.push((b << 4) | (c >> 2));
                match chunk[3] {
                    b'=' => {
                        if !is_last {
                            return None;
                        }
                    }
                    c3 => {
                        let d = b64_val(c3)?;
                        out.push((c << 6) | d);
                    }
                }
            }
        }
    }

    Some(out)
}

fn b64_val(b: u8) -> Option<u8> {
    match b {
        b'A'..=b'Z' => Some(b - b'A'),
        b'a'..=b'z' => Some(b - b'a' + 26),
        b'0'..=b'9' => Some(b - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_standard_base64() {
        assert_eq!(decode_base64("YWRtaW46c2VjcmV0").as_deref(), Some(b"admin:secret".as_slice()));
        assert_eq!(decode_base64("YWJjZA==").as_deref(), Some(b"abcd".as_slice()));
        assert_eq!(decode_base64("YWI=").as_deref(), Some(b"ab".as_slice()));
        assert_eq!(decode_base64("YWJj").as_deref(), Some(b"abc".as_slice()));
    }

    #[test]
    fn rejects_invalid_base64() {
        assert_eq!(decode_base64(""), None);
        assert_eq!(decode_base64("abc"), None);
        assert_eq!(decode_base64("a==b"), None);
        assert_eq!(decode_base64("ab=c"), None);
        assert_eq!(decode_base64("ab==abcd"), None);
        assert_eq!(decode_base64("****"), None);
    }

    #[test]
    fn verifies_basic_auth_header() {
        // admin:secret
        assert!(verify_basic_auth("Basic YWRtaW46c2VjcmV0", "admin", "secret"));
        // admin:p:ass (colon in password)
        assert!(verify_basic_auth("Basic YWRtaW46cDphc3M=", "admin", "p:ass"));
        // wrong password
        assert!(!verify_basic_auth("Basic YWRtaW46d3Jvbmc=", "admin", "secret"));
        // wrong username
        assert!(!verify_basic_auth("Basic dXNlcjpzZWNyZXQ=", "admin", "secret"));
        // missing Basic prefix
        assert!(!verify_basic_auth("Bearer YWRtaW46c2VjcmV0", "admin", "secret"));
        assert!(!verify_basic_auth("", "admin", "secret"));
    }

    #[test]
    fn constant_time_eq_works() {
        assert!(constant_time_eq(b"secret", b"secret"));
        assert!(!constant_time_eq(b"secret", b"secreT"));
        assert!(!constant_time_eq(b"secret", b"secret1"));
        assert!(!constant_time_eq(b"", b"a"));
        assert!(constant_time_eq(b"", b""));
    }
}
