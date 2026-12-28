#[derive(Debug, Clone)]
pub struct HttpResponse {
    pub status: u16,
    pub body: Vec<u8>,
}

pub trait HttpClient: Send + Sync {
    fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        timeout_ms: u32,
        allow_loopback_insecure_tls: bool,
    ) -> Result<HttpResponse, String>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParsedUrl {
    pub https: bool,
    pub host: String,
    pub port: u16,
    pub path_and_query: String,
}

pub fn parse_url(url: &str) -> Result<ParsedUrl, String> {
    let (https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err("unsupported URL scheme".to_string());
    };
    let (authority, path_and_query) = match rest.find('/') {
        Some(idx) => (&rest[..idx], rest[idx..].to_string()),
        None => (rest, "/".to_string()),
    };
    let (host, port) = if let Some((h, p)) = authority.rsplit_once(':') {
        let port_num = p.parse::<u16>().map_err(|_| "invalid port".to_string())?;
        (h.to_string(), port_num)
    } else {
        (authority.to_string(), if https { 443 } else { 80 })
    };
    if host.is_empty() {
        return Err("empty host".to_string());
    }
    Ok(ParsedUrl {
        https,
        host,
        port,
        path_and_query,
    })
}

pub fn default_client() -> Box<dyn HttpClient> {
    #[cfg(windows)]
    {
        Box::new(WinHttpClient)
    }
    #[cfg(not(windows))]
    {
        Box::new(NoopHttpClient)
    }
}

#[cfg(not(windows))]
pub struct NoopHttpClient;

#[cfg(not(windows))]
impl HttpClient for NoopHttpClient {
    fn request(
        &self,
        _method: &str,
        _url: &str,
        _headers: &[(&str, &str)],
        _body: Option<&[u8]>,
        _timeout_ms: u32,
        _allow_loopback_insecure_tls: bool,
    ) -> Result<HttpResponse, String> {
        Err("network client unavailable on non-Windows host".to_string())
    }
}

#[cfg(windows)]
pub struct WinHttpClient;

#[cfg(windows)]
impl WinHttpClient {
    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
}

#[cfg(windows)]
struct HInternet(*mut core::ffi::c_void);

#[cfg(windows)]
impl Drop for HInternet {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe {
                windows_sys::Win32::Networking::WinHttp::WinHttpCloseHandle(self.0);
            }
        }
    }
}

#[cfg(windows)]
impl HttpClient for WinHttpClient {
    fn request(
        &self,
        method: &str,
        url: &str,
        headers: &[(&str, &str)],
        body: Option<&[u8]>,
        timeout_ms: u32,
        allow_loopback_insecure_tls: bool,
    ) -> Result<HttpResponse, String> {
        use std::ptr;
        use windows_sys::Win32::Networking::WinHttp::*;

        let parsed = parse_url(url)?;
        let is_loopback = parsed.host == "127.0.0.1" || parsed.host == "localhost";
        let access_type = if is_loopback {
            WINHTTP_ACCESS_TYPE_NO_PROXY
        } else {
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY
        };

        let ua = Self::to_wide(concat!("AIUsageBarometer/", env!("CARGO_PKG_VERSION")));
        let h_session = HInternet(unsafe {
            WinHttpOpen(ua.as_ptr(), access_type, ptr::null(), ptr::null(), 0)
        });
        if h_session.0.is_null() {
            return Err("WinHttpOpen failed".to_string());
        }

        let t = timeout_ms.min(i32::MAX as u32) as i32;
        unsafe {
            WinHttpSetTimeouts(h_session.0, t, t, t, t);
        }

        let host_w = Self::to_wide(&parsed.host);
        let h_conn = HInternet(unsafe {
            WinHttpConnect(h_session.0, host_w.as_ptr(), parsed.port, 0)
        });
        if h_conn.0.is_null() {
            return Err("WinHttpConnect failed".to_string());
        }

        let method_w = Self::to_wide(method);
        let path_w = Self::to_wide(&parsed.path_and_query);
        let flags = if parsed.https { WINHTTP_FLAG_SECURE } else { 0 };
        let h_req = HInternet(unsafe {
            WinHttpOpenRequest(
                h_conn.0,
                method_w.as_ptr(),
                path_w.as_ptr(),
                ptr::null(),
                ptr::null(),
                ptr::null(),
                flags,
            )
        });
        if h_req.0.is_null() {
            return Err("WinHttpOpenRequest failed".to_string());
        }

        // Only allow self-signed certificates on explicit loopback RPC endpoints (Antigravity daemon).
        if parsed.https && is_loopback && allow_loopback_insecure_tls {
            let sec_flags: u32 = SECURITY_FLAG_IGNORE_UNKNOWN_CA
                | SECURITY_FLAG_IGNORE_CERT_CN_INVALID
                | SECURITY_FLAG_IGNORE_CERT_DATE_INVALID;
            unsafe {
                WinHttpSetOption(
                    h_req.0,
                    WINHTTP_OPTION_SECURITY_FLAGS,
                    &sec_flags as *const u32 as *const core::ffi::c_void,
                    core::mem::size_of::<u32>() as u32,
                );
            }
        }

        let mut header_buf = String::new();
        for (k, v) in headers {
            let clean_v = v.replace(['\r', '\n'], "");
            header_buf.push_str(k);
            header_buf.push_str(": ");
            header_buf.push_str(&clean_v);
            header_buf.push_str("\r\n");
        }
        let header_w = if header_buf.is_empty() {
            None
        } else {
            Some(Self::to_wide(&header_buf))
        };

        let (hdr_ptr, hdr_len) = match &header_w {
            Some(w) => (w.as_ptr(), (w.len() - 1) as u32),
            None => (ptr::null(), 0),
        };
        let (body_ptr, body_len) = match body {
            Some(b) if !b.is_empty() => (b.as_ptr() as *const core::ffi::c_void, b.len() as u32),
            _ => (ptr::null(), 0),
        };

        let sent = unsafe {
            WinHttpSendRequest(
                h_req.0,
                hdr_ptr,
                hdr_len,
                body_ptr,
                body_len,
                body_len,
                0,
            )
        };
        if sent == 0 {
            return Err("WinHttpSendRequest failed".to_string());
        }

        let recv = unsafe { WinHttpReceiveResponse(h_req.0, ptr::null_mut()) };
        if recv == 0 {
            return Err("WinHttpReceiveResponse failed".to_string());
        }

        let mut status: u32 = 0;
        let mut status_len: u32 = core::mem::size_of::<u32>() as u32;
        unsafe {
            WinHttpQueryHeaders(
                h_req.0,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                ptr::null(),
                &mut status as *mut u32 as *mut core::ffi::c_void,
                &mut status_len,
                ptr::null_mut(),
            );
        }

        let mut out = Vec::new();
        const MAX_RESPONSE_BYTES: usize = 128 * 1024 * 1024;
        loop {
            let mut avail: u32 = 0;
            if unsafe { WinHttpQueryDataAvailable(h_req.0, &mut avail) } == 0 {
                break;
            }
            if avail == 0 {
                break;
            }
            let chunk_len = avail.min(65536) as usize;
            let mut chunk = vec![0u8; chunk_len];
            let mut read: u32 = 0;
            if unsafe {
                WinHttpReadData(
                    h_req.0,
                    chunk.as_mut_ptr() as *mut core::ffi::c_void,
                    chunk_len as u32,
                    &mut read,
                )
            } == 0
                || read == 0
            {
                break;
            }
            if out.len().saturating_add(read as usize) > MAX_RESPONSE_BYTES {
                return Err("response exceeded maximum size".to_string());
            }
            out.extend_from_slice(&chunk[..read as usize]);
        }

        Ok(HttpResponse {
            status: status as u16,
            body: out,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_parsing_handles_https_http_and_explicit_ports() {
        assert_eq!(
            parse_url("https://api.anthropic.com/api/oauth/usage").unwrap(),
            ParsedUrl {
                https: true,
                host: "api.anthropic.com".into(),
                port: 443,
                path_and_query: "/api/oauth/usage".into(),
            }
        );
        assert_eq!(
            parse_url("http://127.0.0.1:54321/exa.language_server_pb.LanguageServerService/GetUserStatus").unwrap(),
            ParsedUrl {
                https: false,
                host: "127.0.0.1".into(),
                port: 54321,
                path_and_query: "/exa.language_server_pb.LanguageServerService/GetUserStatus".into(),
            }
        );
        assert!(parse_url("ftp://example.com/file").is_err());
    }
}
