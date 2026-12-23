//! WinHTTP 极简封装：GET 一个 URL，把状态码、长度和内容交给调用方。
//!
//! 直接用系统自带的 `winhttp.dll`，不引 reqwest/ureq：
//! 发布包不用多带 TLS 库，也自动跟随系统代理与证书策略。

use std::os::windows::ffi::OsStrExt;

/// 下载结果。`status` 是 HTTP 状态码（0 表示连接都没建立起来）。
pub struct HttpResponse {
    pub status: u32,
    pub body: Vec<u8>,
    pub content_length: Option<u64>,
    /// 服务端声明的 Content-Encoding（仅用于提示，不在这里解压）。
    pub content_encoding: Option<String>,
}

fn wide(s: &str) -> Vec<u16> {
    let mut v: Vec<u16> = std::ffi::OsStr::new(s).encode_wide().collect();
    v.push(0);
    v
}

struct Handle(*mut std::ffi::c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { windows_sys::Win32::Networking::WinHttp::WinHttpCloseHandle(self.0) };
        }
    }
}

/// 把一个 http(s) URL 拆成 (是否 https, host, port, path)。
pub fn split_url(url: &str) -> Result<(bool, String, u16, String), String> {
    let (https, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(format!("只支持 http/https 地址：{url}"));
    };
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = if let Some(i) = authority.rfind(':') {
        let p = authority[i + 1..]
            .parse::<u16>()
            .map_err(|_| format!("端口不合法：{url}"))?;
        (&authority[..i], p)
    } else {
        (authority, if https { 443 } else { 80 })
    };
    if host.is_empty() {
        return Err(format!("地址缺少主机名：{url}"));
    }
    Ok((https, host.to_string(), port, path.to_string()))
}

/// GET 一个小文件（更新清单），最多 `max_bytes`。
pub fn get(url: &str, max_bytes: usize) -> Result<HttpResponse, String> {
    let (https, host, port, path) = split_url(url)?;

    let agent = wide("di-codex-updater");
    let session = unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpOpen(
            agent.as_ptr(),
            windows_sys::Win32::Networking::WinHttp::WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        )
    };
    if session.is_null() {
        return Err("初始化 WinHTTP 失败".into());
    }
    let session = Handle(session);
    unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpSetTimeouts(
            session.0, 6000, 8000, 8000, 15000,
        );
    }

    let whost = wide(&host);
    let conn = unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpConnect(session.0, whost.as_ptr(), port, 0)
    };
    if conn.is_null() {
        return Err(format!("连接不到 {host}:{port}"));
    }
    let conn = Handle(conn);

    let verb = wide("GET");
    let wpath = wide(&path);
    let flags = if https {
        windows_sys::Win32::Networking::WinHttp::WINHTTP_FLAG_SECURE
    } else {
        0
    };
    let req = unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpOpenRequest(
            conn.0,
            verb.as_ptr(),
            wpath.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        )
    };
    if req.is_null() {
        return Err("创建 HTTP 请求失败".into());
    }
    let req = Handle(req);

    // 不缓存旧清单
    let hdrs = wide("Cache-Control: no-cache\r\n");
    unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpAddRequestHeaders(
            req.0,
            hdrs.as_ptr(),
            (hdrs.len() - 1) as u32,
            windows_sys::Win32::Networking::WinHttp::WINHTTP_ADDREQ_FLAG_ADD,
        )
    };

    let ok = unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpSendRequest(
            req.0,
            std::ptr::null(),
            0,
            std::ptr::null(),
            0,
            0,
            0,
        )
    };
    if ok == 0 {
        return Err(format!(
            "请求 {host}{path} 失败（错误码 {}）",
            unsafe { windows_sys::Win32::Foundation::GetLastError() }
        ));
    }
    let ok = unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpReceiveResponse(req.0, std::ptr::null_mut())
    };
    if ok == 0 {
        return Err("等待服务器响应超时".into());
    }

    // 状态码
    let mut status: u32 = 0;
    let mut len = std::mem::size_of::<u32>() as u32;
    unsafe {
        windows_sys::Win32::Networking::WinHttp::WinHttpQueryHeaders(
            req.0,
            windows_sys::Win32::Networking::WinHttp::WINHTTP_QUERY_STATUS_CODE
                | windows_sys::Win32::Networking::WinHttp::WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut _,
            &mut len,
            std::ptr::null_mut(),
        )
    };

    fn header(req: *mut std::ffi::c_void, name: &str) -> Option<String> {
        use windows_sys::Win32::Networking::WinHttp::{WinHttpQueryHeaders, WINHTTP_QUERY_CUSTOM};
        // WINHTTP_QUERY_CUSTOM 的缓冲区长度是**字节数**，返回的长度也是字节数；
        // 头部值实际只用到 ASCII，按低字节取即可。
        let wname = wide(name);
        let capacity = 1024usize;
        let mut buf = vec![0u16; capacity];
        let mut len: u32 = (capacity * 2) as u32;
        let ok = unsafe {
            WinHttpQueryHeaders(
                req,
                WINHTTP_QUERY_CUSTOM,
                wname.as_ptr(),
                buf.as_mut_ptr() as *mut _,
                &mut len,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return None;
        }
        let chars = (len as usize / 2).min(capacity);
        let text: String = buf[..chars]
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| *c as u8 as char)
            .collect();
        let text = text.trim().to_string();
        if text.is_empty() {
            None
        } else {
            Some(text)
        }
    }

    let content_encoding = header(req.0, "Content-Encoding");

    // 读 body：先看 Content-Length，再边读边攒；超过 max_bytes 直接判定异常。
    let mut body = Vec::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let mut avail: u32 = 0;
        let ok = unsafe {
            windows_sys::Win32::Networking::WinHttp::WinHttpQueryDataAvailable(req.0, &mut avail)
        };
        if ok == 0 {
            break;
        }
        if avail == 0 {
            break;
        }
        let mut read: u32 = 0;
        let ok = unsafe {
            windows_sys::Win32::Networking::WinHttp::WinHttpReadData(
                req.0,
                buf.as_mut_ptr() as *mut _,
                buf.len() as u32,
                &mut read,
            )
        };
        if ok == 0 || read == 0 {
            break;
        }
        body.extend_from_slice(&buf[..read as usize]);
        if body.len() > max_bytes {
            return Err(format!(
                "响应超过 {} KB 上限，已中止",
                max_bytes / 1024
            ));
        }
    }

    let content_length = header(req.0, "Content-Length")
        .and_then(|v| v.parse::<u64>().ok())
        .or_else(|| if body.is_empty() { None } else { Some(body.len() as u64) });

    Ok(HttpResponse {
        status,
        body,
        content_length,
        content_encoding,
    })
}
