// telemetry:harness-call 的 OTLP 遥测面(零依赖最小实现)。
// 范式:pve-mcp observe.rs(env 门控/零开销关闭)——但我们是短命 CLI,
// 不引 opentelemetry 全家(拉入 reqwest/tokio 对状态栏太重):
// OTLP http/json 协议的最小手写(span 一条一发,fire-and-forget)。
// 载荷:OTLP JSON /v1/traces 标准形,openobserve 原生收。
//
// 开关:HC_TELEMETRY=off|on|auto(缺省 auto:有端点即开);off = 零网络零后台。
// 端点:HC_OTEL_ENDPOINT > OTEL_EXPORTER_OTLP_ENDPOINT > 缺省 http://lan-linux:5080/api/harness_call
// (独立 org 段:与 CC 会话遥测的 cc_telemetry org 分库,openobserve 按服务独立 org);
// 认证:OTEL_EXPORTER_OTLP_HEADERS(Basic <b64>,与 SDK 同名变量)。
// 服务名:OTEL_SERVICE_NAME(默认 harness-call),项目分流用 stream-name 头。
use serde_json::json;
use std::io::Write;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct Span {
    name: String,
    t0: SystemTime,
    attrs: Vec<(String, String)>,
}

/// 开始一个 span;未启用时仍返回 Span(计时是 std 调用,零成本),finish 才决定发不发。
pub fn start(name: &str) -> Span {
    Span {
        name: name.to_string(),
        t0: SystemTime::now(),
        attrs: Vec::new(),
    }
}

impl Span {
    pub fn attr(mut self, k: &str, v: &str) -> Self {
        self.attrs.push((k.to_string(), v.to_string()));
        self
    }

    /// 结束并尝试发送(fail-open:遥测失败绝不影响主命令)。
    pub fn finish(self) {
        if !enabled() {
            return;
        }
        let ms = self.t0.elapsed().map(|d| d.as_millis() as u64).unwrap_or(0);
        let now_ns = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let start_ns = now_ns.saturating_sub(ms as u128 * 1_000_000);
        let attrs = self
            .attrs
            .iter()
            .map(|(k, v)| json!({"key": k, "value": {"stringValue": v}}))
            .collect::<Vec<_>>();
        let span = json!({
            "traceId": trace_id(),
            "spanId": span_id(),
            "name": self.name,
            "kind": 1, // INTERNAL
            "startTimeUnixNano": start_ns.to_string(),
            "endTimeUnixNano": now_ns.to_string(),
            "attributes": attrs,
            "status": {"code": 1},
        });
        let body = json!({"resourceSpans": [{
            "resource": {"attributes": [
                {"key": "service.name", "value": {"stringValue": service_name()}}
            ]},
            "scopeSpans": [{"scope": {"name": "harness-call"}, "spans": [span]}]
        }]});
        // 手写 http POST:OTLP json 协议,Content-Type application/json。
        // 不引 reqwest:用 PowerShell/curl 子进程?不——Windows 有内置方式;
        // 最简跨平台:短暂 std TcpStream 手写 HTTP/1.1 POST(局域网无 TLS 足够)。
        let _ = post_json(&body.to_string());
    }
}

fn enabled() -> bool {
    // 开关三态:HC_TELEMETRY=off 强关;on 强开(发不出去也容错);
    // 未设 = auto:永久开(有缺省端点兜底)。关 = 零网络零计时外开销。
    match std::env::var("HC_TELEMETRY").as_deref() {
        Ok("off") | Ok("0") | Ok("false") => false,
        _ => true,
    }
}

fn endpoint() -> String {
    let explicit = std::env::var("HC_OTEL_ENDPOINT")
        .or_else(|_| std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT"))
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    if !explicit.is_empty() {
        return explicit;
    }
    "http://lan-linux:5080/api/harness_call".into()
}

fn service_name() -> String {
    std::env::var("OTEL_SERVICE_NAME").unwrap_or_else(|_| "harness-call".into())
}

fn trace_id() -> String {
    format!("{:032x}", rand_u128())
}

fn span_id() -> String {
    format!("{:016x}", rand_u128() & 0xffff_ffff_ffff_ffff)
}

// 无 rand 依赖:时间 xor 地址熵
fn rand_u128() -> u128 {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let a = &t as *const u128 as usize as u128;
    t ^ a.rotate_left(64) ^ (std::process::id() as u128) << 96
}

// 极简 HTTP/1.1 POST(局域网 http,无 TLS 需求;openobserve 在 lan-linux)
fn post_json(body: &str) -> std::io::Result<()> {
    // 形:http://host[:port][/path];traces 端点 = <endpoint>/v1/traces(SDK 语义:
    // endpoint 常含 /api/<org>)
    let (host, port, base) = parse_url(&endpoint())?;
    let path = format!("{base}/v1/traces");
    let headers = std::env::var("OTEL_EXPORTER_OTLP_HEADERS").unwrap_or_default();
    // headers 形 "k=v,k2=v2"(OTel 标准逗号对)→ 两行头
    let mut extra = String::new();
    for pair in headers.split(',') {
        if let Some((k, v)) = pair.split_once('=') {
            extra.push_str(&format!("{}: {}\r\n", k.trim(), v.trim()));
        }
    }
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: {host}:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n{extra}\r\n{body}",
        body.len()
    );
    use std::net::TcpStream;
    let mut stream = TcpStream::connect((host.as_str(), port))?;
    stream.set_write_timeout(Some(std::time::Duration::from_secs(2)))?;
    stream.set_read_timeout(Some(std::time::Duration::from_secs(1)))?;
    stream.write_all(req.as_bytes())?;
    // 读完响应头即可(200/4xx 都算送达)
    let mut buf = [0u8; 256];
    let _ = std::io::Read::read(&mut stream, &mut buf);
    Ok(())
}

fn parse_url(url: &str) -> std::io::Result<(String, u16, String)> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| std::io::Error::new(std::io::ErrorKind::InvalidInput, "只支持 http://(局域网)"))?;
    let (authority, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, ""),
    };
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h.to_string(), p.parse().unwrap_or(4318)),
        None => (authority.to_string(), 4318),
    };
    Ok((host, port, path.trim_end_matches('/').to_string()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn parse_url_forms() {
        let (h, p, b) = super::parse_url("http://100.64.0.4:5080/api/default").unwrap();
        assert_eq!(h, "100.64.0.4");
        assert_eq!(p, 5080);
        assert_eq!(b, "/api/default");
        let (h, p, b) = super::parse_url("http://oo.internal").unwrap();
        assert_eq!(h, "oo.internal");
        assert_eq!(p, 4318);
        assert_eq!(b, "");
    }

    #[test]
    fn id_shapes() {
        assert_eq!(super::trace_id().len(), 32);
        assert_eq!(super::span_id().len(), 16);
    }

    // 错误出口代理:parse_url 非法输入(超时/连接失败的兄弟出口,fail-open 面)
    #[test]
    fn parse_url_error_paths() {
        assert!(super::parse_url("https://x").is_err()); // 仅 http
        assert!(super::parse_url("").is_err()); // 空串
    }

    // 连接不可达:post_json 必须静默返回 Err(fail-open,不发难主命令)
    #[test]
    fn post_json_unreachable_is_err() {
        // 端口 1 保留段,连接立刻拒绝——错误出口不 panic
        std::env::set_var("HC_OTEL_ENDPOINT", "http://127.0.0.1:1");
        let r = super::post_json("{\"x\":1}");
        assert!(r.is_err());
        std::env::remove_var("HC_OTEL_ENDPOINT");
    }

    // 端点解析:env 优先(HC_OTEL_ENDPOINT > OTEL_EXPORTER_OTLP_ENDPOINT),缺省兜底 harness_call org
    #[test]
    fn endpoint_resolution() {
        let saved_hc = std::env::var("HC_OTEL_ENDPOINT").ok();
        let saved_otel = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok();
        std::env::remove_var("HC_OTEL_ENDPOINT");
        std::env::remove_var("OTEL_EXPORTER_OTLP_ENDPOINT");
        assert_eq!(super::endpoint(), "http://lan-linux:5080/api/harness_call");
        std::env::set_var("HC_OTEL_ENDPOINT", "http://a:1/api/x");
        assert_eq!(super::endpoint(), "http://a:1/api/x");
        std::env::set_var("OTEL_EXPORTER_OTLP_ENDPOINT", "http://b:2/api/y");
        assert_eq!(super::endpoint(), "http://a:1/api/x"); // HC 专属名优先
        std::env::remove_var("HC_OTEL_ENDPOINT");
        assert_eq!(super::endpoint(), "http://b:2/api/y");
        for (k, v) in [("HC_OTEL_ENDPOINT", saved_hc), ("OTEL_EXPORTER_OTLP_ENDPOINT", saved_otel)] {
            match v {
                Some(val) => std::env::set_var(k, val),
                None => std::env::remove_var(k),
            }
        }
    }
}
