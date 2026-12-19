use axum::http::{header, HeaderMap};

use crate::config::Config;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedOrigin {
    pub scheme: &'static str,
    pub host: String,
}

impl ResolvedOrigin {
    pub fn as_origin(&self) -> String {
        format!("{}://{}", self.scheme, self.host)
    }

    pub fn is_https(&self) -> bool {
        self.scheme == "https"
    }

    fn matches(&self, other: &ResolvedOrigin) -> bool {
        self.scheme == other.scheme && self.host.eq_ignore_ascii_case(&other.host)
    }
}

pub fn parse_origin(raw: &str) -> Result<ResolvedOrigin, String> {
    let trimmed = raw.trim().trim_end_matches('/');
    let (scheme, rest) = if let Some(rest) = trimmed
        .strip_prefix("https://")
        .or_else(|| trimmed.strip_prefix("HTTPS://"))
    {
        ("https", rest)
    } else if let Some(rest) = trimmed
        .strip_prefix("http://")
        .or_else(|| trimmed.strip_prefix("HTTP://"))
    {
        ("http", rest)
    } else if let Some((scheme_part, rest)) = trimmed.split_once("://") {
        if scheme_part.eq_ignore_ascii_case("https") {
            ("https", rest)
        } else if scheme_part.eq_ignore_ascii_case("http") {
            ("http", rest)
        } else {
            return Err(format!("unsupported scheme '{scheme_part}' (expected http or https)"));
        }
    } else {
        return Err("origin must start with http:// or https://".to_string());
    };

    if !is_valid_host(rest) {
        return Err(format!("invalid host '{rest}' in origin"));
    }

    Ok(ResolvedOrigin {
        scheme,
        host: rest.to_string(),
    })
}

pub fn resolve_request_origin(
    headers: &HeaderMap,
    trust_proxy_headers: bool,
) -> Option<ResolvedOrigin> {
    let (forwarded_proto, forwarded_host) = if trust_proxy_headers {
        parse_forwarded_header(headers)
    } else {
        (None, None)
    };

    let scheme = if trust_proxy_headers {
        forwarded_proto
            .or_else(|| {
                headers
                    .get("x-forwarded-proto")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.split(',').next())
                    .and_then(parse_scheme)
            })
            .unwrap_or("http")
    } else {
        "http"
    };

    let host = if trust_proxy_headers {
        forwarded_host
            .or_else(|| {
                headers
                    .get("x-forwarded-host")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|v| v.split(',').next())
                    .map(str::trim)
                    .filter(|h| is_valid_host(h))
                    .map(str::to_string)
            })
            .or_else(|| extract_host_header(headers))
    } else {
        extract_host_header(headers)
    }?;

    Some(ResolvedOrigin { scheme, host })
}

pub fn resolve_public_origin(headers: &HeaderMap, config: &Config) -> Option<ResolvedOrigin> {
    if let Some(ref configured) = config.public_origin {
        parse_origin(configured).ok()
    } else {
        resolve_request_origin(headers, config.trust_proxy_headers)
    }
}

pub fn is_allowed_origin(
    request_origin_header: &str,
    headers: &HeaderMap,
    config: &Config,
) -> bool {
    let Ok(req_origin) = parse_origin(request_origin_header) else {
        return false;
    };

    if let Some(ref configured) = config.public_origin {
        if parse_origin(configured).is_ok_and(|cfg_origin| cfg_origin.matches(&req_origin)) {
            return true;
        }
    }

    resolve_request_origin(headers, config.trust_proxy_headers)
        .is_some_and(|srv_origin| srv_origin.matches(&req_origin))
}

fn parse_scheme(raw: &str) -> Option<&'static str> {
    let trimmed = raw.trim();
    if trimmed.eq_ignore_ascii_case("https") {
        Some("https")
    } else if trimmed.eq_ignore_ascii_case("http") {
        Some("http")
    } else {
        None
    }
}

fn extract_host_header(headers: &HeaderMap) -> Option<String> {
    headers
        .get(header::HOST)
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|h| is_valid_host(h))
        .map(str::to_string)
}

fn parse_forwarded_header(headers: &HeaderMap) -> (Option<&'static str>, Option<String>) {
    let Some(raw) = headers.get(header::FORWARDED).and_then(|v| v.to_str().ok()) else {
        return (None, None);
    };
    let Some(first_element) = raw.split(',').next() else {
        return (None, None);
    };

    let mut proto = None;
    let mut host = None;

    for pair in first_element.split(';') {
        let Some((key, val)) = pair.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let val = val.trim().trim_matches('"');

        if key.eq_ignore_ascii_case("proto") && proto.is_none() {
            proto = parse_scheme(val);
        } else if key.eq_ignore_ascii_case("host") && host.is_none() && is_valid_host(val) {
            host = Some(val.to_string());
        }
    }

    (proto, host)
}

fn is_valid_host(host: &str) -> bool {
    !host.is_empty()
        && host.bytes().all(|b| b.is_ascii_graphic())
        && !host.contains(['/', '?', '#', '@', '\\'])
}

#[cfg(test)]
mod tests {
    use axum::http::HeaderValue;

    use super::*;

    fn test_config(public_origin: Option<&str>, trust_proxy_headers: bool) -> Config {
        Config {
            admin_password: "secret".to_string(),
            database_path: ":memory:".to_string(),
            bind_addr: "127.0.0.1:0".to_string(),
            default_country_code: None,
            public_origin: public_origin.map(str::to_string),
            trust_proxy_headers,
            prefill_path: None,
        }
    }

    #[test]
    fn parses_valid_and_invalid_origins() {
        assert_eq!(
            parse_origin("https://ticket.tail.ts.net/"),
            Ok(ResolvedOrigin {
                scheme: "https",
                host: "ticket.tail.ts.net".to_string(),
            })
        );
        assert_eq!(
            parse_origin("HTTP://localhost:3000"),
            Ok(ResolvedOrigin {
                scheme: "http",
                host: "localhost:3000".to_string(),
            })
        );

        assert!(parse_origin("ticket.tail.ts.net").is_err());
        assert!(parse_origin("ftp://example.com").is_err());
        assert!(parse_origin("https://example.com/subpath").is_err());
        assert!(parse_origin("https://user@example.com").is_err());
        assert!(parse_origin("https://").is_err());
    }

    #[test]
    fn ignores_proxy_headers_when_untrusted() {
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("localhost:3000"));
        headers.insert("x-forwarded-proto", HeaderValue::from_static("https"));
        headers.insert(
            "x-forwarded-host",
            HeaderValue::from_static("spoofed.example"),
        );

        let resolved = resolve_request_origin(&headers, false).unwrap();
        assert_eq!(resolved.as_origin(), "http://localhost:3000");
        assert!(!resolved.is_https());
    }

    #[test]
    fn respects_forwarded_and_x_forwarded_headers_when_trusted() {
        let mut xfh = HeaderMap::new();
        xfh.insert(header::HOST, HeaderValue::from_static("127.0.0.1:3000"));
        xfh.insert(
            "x-forwarded-proto",
            HeaderValue::from_static("https, http"),
        );
        xfh.insert(
            "x-forwarded-host",
            HeaderValue::from_static("ticket.tail.ts.net, internal"),
        );
        let r = resolve_request_origin(&xfh, true).unwrap();
        assert_eq!(r.as_origin(), "https://ticket.tail.ts.net");
        assert!(r.is_https());

        // Fallback to Host when X-Forwarded-Host is absent
        let mut host_only = HeaderMap::new();
        host_only.insert(header::HOST, HeaderValue::from_static("ticket.tail.ts.net"));
        host_only.insert("x-forwarded-proto", HeaderValue::from_static("https"));
        assert_eq!(
            resolve_request_origin(&host_only, true).unwrap().as_origin(),
            "https://ticket.tail.ts.net"
        );

        // RFC 7239 Forwarded header takes precedence
        let mut fwd = HeaderMap::new();
        fwd.insert(
            header::FORWARDED,
            HeaderValue::from_static("for=1.2.3.4;proto=\"https\";host=\"fwd.ts.net\", proto=http"),
        );
        fwd.insert("x-forwarded-proto", HeaderValue::from_static("http"));
        fwd.insert("x-forwarded-host", HeaderValue::from_static("other.ts.net"));
        assert_eq!(
            resolve_request_origin(&fwd, true).unwrap().as_origin(),
            "https://fwd.ts.net"
        );
    }

    #[test]
    fn public_origin_overrides_proxy_headers() {
        let cfg = test_config(Some("https://public.example"), true);
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("127.0.0.1:3000"));
        headers.insert("x-forwarded-proto", HeaderValue::from_static("http"));
        headers.insert("x-forwarded-host", HeaderValue::from_static("other.example"));

        assert_eq!(
            resolve_public_origin(&headers, &cfg).unwrap().as_origin(),
            "https://public.example"
        );
    }

    #[test]
    fn validates_allowed_origin() {
        let cfg = test_config(Some("https://ticket.tail.ts.net"), true);
        let mut headers = HeaderMap::new();
        headers.insert(header::HOST, HeaderValue::from_static("localhost:3000"));

        // Matches configured PUBLIC_ORIGIN (case-insensitive host)
        assert!(is_allowed_origin("https://TICKET.TAIL.TS.NET", &headers, &cfg));
        // Matches actual local request origin
        assert!(is_allowed_origin("http://localhost:3000", &headers, &cfg));
        // Rejects scheme mismatch (downgrade)
        assert!(!is_allowed_origin("http://ticket.tail.ts.net", &headers, &cfg));
        assert!(!is_allowed_origin("https://localhost:3000", &headers, &cfg));
        // Rejects foreign host
        assert!(!is_allowed_origin("https://evil.example", &headers, &cfg));
    }
}
