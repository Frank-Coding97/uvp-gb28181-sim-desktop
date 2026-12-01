//! GB28181 SIP 请求构造。
//!
//! 构造设备侧发出的 REGISTER 与 MESSAGE(Keepalive)请求。
//! 头字段(Via/From/To/Contact/CSeq/Call-ID/Max-Forwards/Expires)按 GB28181 惯例填充。

use sip_core::{Headers, Method, Request};

use crate::device::DeviceConfig;

/// 生成随机 token(用于 branch/tag/Call-ID),避免碰撞。
pub fn rand_token(prefix: &str) -> String {
    let n: u64 = rand::random();
    format!("{prefix}{n:016x}")
}

/// 把 MANSCDP XML(UTF-8 String)按信令编码转为报文体字节(§6.10,修复中文乱码)。
///
/// 同时把 `<?xml ... encoding="..."?>` 声明改写为实际编码,保证声明与字节一致
/// (原代码声明固定 GB2312 但字节是 UTF-8,导致平台解码中文乱码)。
///
/// GB2312 实际用 **GBK** 编码:GB2312 是 EUC-CN 严格子集,编不出「镕」这类字,
/// 而平台侧对 `GB2312` 声明也是取 GBK 解码器(`encodingForLabel` 注释:
/// "GBK is the compatible superset used by deployed devices")。声明仍写 GB2312 ——
/// 2016 平台不一定认 GBK 这个名字,但认 GB2312;字节用超集,对常用字完全一致。
pub fn encode_xml_body(xml: &str, encoding: common::SignalingEncoding) -> Vec<u8> {
    // 1) 改写 XML 声明里的 encoding 值以匹配实际编码。
    let fixed = rewrite_xml_encoding(xml, encoding.xml_name());
    // 2) 按目标字符集编码字节。
    match encoding {
        common::SignalingEncoding::Utf8 => fixed.into_bytes(),
        common::SignalingEncoding::Gb2312 => {
            let (bytes, _, _) = encoding_rs::GBK.encode(&fixed);
            bytes.into_owned()
        }
        common::SignalingEncoding::Gb18030 => {
            let (bytes, _, _) = encoding_rs::GB18030.encode(&fixed);
            bytes.into_owned()
        }
    }
}

/// 把 XML **声明**里的 `encoding="XXX"` 改成给定值;无声明则原样返回。
///
/// 只动 prolog(`<?xml ... ?>`)内的那一处。不能用「全局首个 `encoding="` 」定位:
/// 正文里完全可能出现同名属性(描述字段里嵌一段 XML、或带 CDATA 的配置回显),
/// 那样会把正文内容改坏,而声明反而没变 —— 声明与字节再次不一致。
fn rewrite_xml_encoding(xml: &str, enc_name: &str) -> String {
    let Some(start) = xml.find("<?xml") else {
        return xml.to_string();
    };
    let Some(rel_end) = xml[start..].find("?>") else {
        return xml.to_string();
    };
    let end = start + rel_end;
    let prolog = &xml[start..end];
    let Some(at) = prolog.find("encoding") else {
        return xml.to_string();
    };
    let rest = &prolog[at..];
    let Some(eq) = rest.find('=') else {
        return xml.to_string();
    };
    let after_quote = &rest[eq + 1..];
    let trimmed = after_quote.trim_start();
    let Some(quote) = trimmed.chars().next() else {
        return xml.to_string();
    };
    if quote != '"' && quote != '\'' {
        return xml.to_string();
    }
    let Some(value_len) = trimmed[1..].find(quote) else {
        return xml.to_string();
    };
    let value_start = at + eq + 1 + (after_quote.len() - trimmed.len()) + 1;
    let mut patched = String::with_capacity(prolog.len() + enc_name.len());
    patched.push_str(&prolog[..value_start]);
    patched.push_str(enc_name);
    patched.push_str(&prolog[value_start + value_len..]);
    format!("{}{}{}", &xml[..start], patched, &xml[end..])
}

/// 把入站报文体字节按信令编码解码为 UTF-8 String(供解析)。
///
/// 优先按报文**自己声明的**编码解码,只有拿不到声明时才回退到配置值。
/// 理由:配置只描述本端出站意图,描述不了对端实际发了什么 —— 本端配 UTF-8、
/// 平台按 2022 发 GB18030 时,死死按配置解会把中文解成乱码,而报文里明明写着编码名。
pub fn decode_xml_body(bytes: &[u8], encoding: common::SignalingEncoding) -> String {
    decode_with(declared_xml_encoding(bytes).unwrap_or(encoding), bytes)
}

fn decode_with(encoding: common::SignalingEncoding, bytes: &[u8]) -> String {
    match encoding {
        common::SignalingEncoding::Utf8 => String::from_utf8_lossy(bytes).into_owned(),
        // GB2312 声明按 GBK 解(超集,兼容严格子集字节)。
        common::SignalingEncoding::Gb2312 => {
            let (text, _, _) = encoding_rs::GBK.decode(bytes);
            text.into_owned()
        }
        common::SignalingEncoding::Gb18030 => {
            let (text, _, _) = encoding_rs::GB18030.decode(bytes);
            text.into_owned()
        }
    }
}

/// 从报文**字节**里读 XML 声明中的编码名。
///
/// 只看前 1KB,并把非 ASCII 字节当空格 —— 三种候选编码的声明部分都是纯 ASCII,
/// 所以这段不需要先知道编码就能读出来,这正是「按声明解码」能自举的原因。
/// 只在 prolog(`<?xml ... ?>`)范围内找 `encoding=`,避免正文里恰好的
/// `encoding="..."`(如带 CDATA 的描述字段)被误认。
fn declared_xml_encoding(bytes: &[u8]) -> Option<common::SignalingEncoding> {
    const WINDOW: usize = 1024;
    let head: String = bytes
        .iter()
        .take(WINDOW)
        .map(|&b| if (0x20..=0x7E).contains(&b) { b as char } else { ' ' })
        .collect();
    let start = head.find("<?xml")?;
    let end = start + head[start..].find("?>")?;
    let prolog = &head[start..end];
    let at = prolog.find("encoding")? + "encoding".len();
    let rest = &prolog[at..];
    let after_eq = rest.get(rest.find('=')? + 1..)?.trim_start();
    let quote = after_eq.chars().next()?;
    if quote != '"' && quote != '\'' {
        return None;
    }
    let value = &after_eq[1..];
    let close = value.find(quote)?;
    Some(common::SignalingEncoding::from_str_lenient(&value[..close]))
}

/// 构造一次注册会话所需的标识(同一会话内 from-tag/call-id 保持一致)。
#[derive(Debug, Clone)]
pub struct DialogIds {
    /// From tag。
    pub from_tag: String,
    /// Call-ID。
    pub call_id: String,
}

impl DialogIds {
    /// 新建一组随机标识。
    pub fn new() -> Self {
        DialogIds {
            from_tag: rand_token(""),
            call_id: rand_token(""),
        }
    }
}

impl Default for DialogIds {
    fn default() -> Self {
        Self::new()
    }
}

/// 设备侧 SIP URI:`sip:<device_id>@<domain>`。
fn device_aor(cfg: &DeviceConfig) -> String {
    format!("sip:{}@{}", cfg.device_id, cfg.server_domain)
}

/// 平台国标 ID。旧配置没有独立字段时沿用原 server_domain 语义。
fn platform_id(cfg: &DeviceConfig) -> &str {
    if cfg.server_id.trim().is_empty() {
        &cfg.server_domain
    } else {
        &cfg.server_id
    }
}

/// 平台网络目标 URI:`sip:<server_id>@<host>:<port>`。
fn platform_uri(cfg: &DeviceConfig) -> String {
    format!(
        "sip:{}@{}:{}",
        platform_id(cfg),
        cfg.server_host,
        cfg.server_port
    )
}

/// 平台逻辑 AOR:`sip:<server_id>@<domain>`。
fn platform_aor(cfg: &DeviceConfig) -> String {
    format!("sip:{}@{}", platform_id(cfg), cfg.server_domain)
}

/// 构造 REGISTER 请求。`authorization` 为 None 时是首次(无鉴权)请求;
/// 为 Some 时是携带 Authorization 的重新请求。每次调用生成新的 Via branch;
/// `cseq` 递增,`local` 为本端 host:port。
pub fn register(
    cfg: &DeviceConfig,
    ids: &DialogIds,
    cseq: u32,
    local_host: &str,
    local_port: u16,
    authorization: Option<&str>,
    expires: u32,
) -> Request {
    let aor = device_aor(cfg);
    let mut headers = Headers::new();
    headers.append(
        "Via",
        format!(
            "SIP/2.0/{} {}:{};rport;branch={}",
            cfg.transport,
            local_host,
            local_port,
            rand_token("z9hG4bK")
        ),
    );
    headers.append("From", format!("<{aor}>;tag={}", ids.from_tag));
    headers.append("To", format!("<{aor}>"));
    headers.append("Call-ID", ids.call_id.clone());
    headers.append("CSeq", format!("{cseq} REGISTER"));
    headers.append(
        "Contact",
        format!("<sip:{}@{}:{}>", cfg.device_id, local_host, local_port),
    );
    headers.append("Max-Forwards", "70");
    headers.append("Expires", expires.to_string());
    headers.append("User-Agent", "UVP-GB28181-Sim");
    headers.append("X-GB-Ver", cfg.gb_version.x_gb_ver());
    if let Some(auth) = authorization {
        headers.append("Authorization", auth.to_string());
    }
    Request {
        method: Method::Register,
        uri: platform_uri(cfg),
        headers,
        body: Vec::new(),
    }
}

/// 构造承载 MANSCDP XML 的 MESSAGE 请求(如 Keepalive)。
pub fn message_xml(
    cfg: &DeviceConfig,
    ids: &DialogIds,
    cseq: u32,
    local_host: &str,
    local_port: u16,
    xml: &str,
) -> Request {
    let aor = device_aor(cfg);
    let mut headers = Headers::new();
    headers.append(
        "Via",
        format!(
            "SIP/2.0/{} {}:{};rport;branch={}",
            cfg.transport,
            local_host,
            local_port,
            rand_token("z9hG4bK")
        ),
    );
    headers.append("From", format!("<{aor}>;tag={}", ids.from_tag));
    headers.append("To", format!("<{}>", platform_aor(cfg)));
    headers.append("Call-ID", ids.call_id.clone());
    headers.append("CSeq", format!("{cseq} MESSAGE"));
    headers.append("Max-Forwards", "70");
    headers.append("Content-Type", "Application/MANSCDP+xml");
    Request {
        method: Method::Message,
        uri: platform_uri(cfg),
        headers,
        body: encode_xml_body(xml, cfg.signaling_encoding),
    }
}

/// 语音广播/对讲下行对话的标识(设备作为 UAC 主动发 INVITE)。
///
/// 与注册用的 [`DialogIds`] 分开:广播是一次独立对话,平台按 Call-ID 认领
/// (`ClaimBroadcastDialog`),沿用注册的 Call-ID 会让平台的 Broadcast 会话匹配不上。
#[derive(Debug, Clone)]
pub struct BroadcastDialogIds {
    /// 本端 From-tag(同时是 200 OK 后 ACK/BYE 的 From-tag)。
    pub local_tag: String,
    /// 本次 INVITE 的 Call-ID。
    pub call_id: String,
    /// 被广播的通道 ID(Subject 的 senderId,也决定平台按通道匹配会话)。
    pub channel_id: String,
    /// 平台侧音源 ID(Broadcast 通知的 SourceID,Subject 的 receiverId)。
    pub source_id: String,
    /// INVITE 的 CSeq 序号(ACK 沿用,BYE 用 +1)。
    pub cseq: u32,
    /// 设备侧 SSRC(写进 SDP `y=` 与 Subject)。
    pub ssrc: u32,
}

impl BroadcastDialogIds {
    /// 新建一组随机会话标识。
    pub fn new(channel_id: &str, source_id: &str) -> Self {
        BroadcastDialogIds {
            local_tag: rand_token(""),
            call_id: rand_token(""),
            channel_id: channel_id.to_string(),
            source_id: source_id.to_string(),
            cseq: 1,
            ssrc: rand::random::<u32>() & 0x7FFF_FFFF,
        }
    }
}

/// 构造设备发起的语音广播 INVITE(§9.8 / F.2.1)。
///
/// From/Contact 用**设备 ID**(平台据此反查设备),Subject 用
/// `{通道ID}:{ssrc},{平台音源ID}:0`(平台据此匹配 Broadcast 会话)。
pub fn invite_broadcast(
    cfg: &DeviceConfig,
    ids: &BroadcastDialogIds,
    sdp: &str,
    local_host: &str,
    local_port: u16,
) -> Request {
    let mut headers = Headers::new();
    headers.append(
        "Via",
        format!(
            "SIP/2.0/{} {}:{};rport;branch={}",
            cfg.transport,
            local_host,
            local_port,
            rand_token("z9hG4bK")
        ),
    );
    headers.append(
        "From",
        format!("<{}>;tag={}", device_aor(cfg), ids.local_tag),
    );
    headers.append("To", format!("<{}>", platform_uri(cfg)));
    headers.append("Call-ID", ids.call_id.clone());
    headers.append("CSeq", format!("{} INVITE", ids.cseq));
    headers.append(
        "Contact",
        format!("<sip:{}@{}:{}>", cfg.device_id, local_host, local_port),
    );
    headers.append(
        "Subject",
        format!(
            "{}:{},{}:0",
            ids.channel_id, ids.ssrc, ids.source_id
        ),
    );
    headers.append("Content-Type", "application/sdp");
    headers.append("Max-Forwards", "70");
    headers.append("User-Agent", "UVP-GB28181-Sim");
    headers.append("X-GB-Ver", cfg.gb_version.x_gb_ver());
    Request {
        method: Method::Invite,
        uri: platform_uri(cfg),
        headers,
        body: sdp.as_bytes().to_vec(),
    }
}

/// 构造广播对话 2xx 的 ACK(RFC 3261 §13.2.2.4)。
///
/// `remote_target` 为平台 200 OK 的 Contact(可能带端口),缺省回退到平台 URI。
pub fn ack_broadcast(
    cfg: &DeviceConfig,
    ids: &BroadcastDialogIds,
    remote_tag: &str,
    remote_target: Option<&str>,
    local_host: &str,
    local_port: u16,
) -> Request {
    let mut headers = Headers::new();
    headers.append(
        "Via",
        format!(
            "SIP/2.0/{} {}:{};rport;branch={}",
            cfg.transport,
            local_host,
            local_port,
            rand_token("z9hG4bK")
        ),
    );
    headers.append(
        "From",
        format!("<{}>;tag={}", device_aor(cfg), ids.local_tag),
    );
    headers.append(
        "To",
        format!("<{}>;tag={remote_tag}", platform_uri(cfg)),
    );
    headers.append("Call-ID", ids.call_id.clone());
    headers.append("CSeq", format!("{} ACK", ids.cseq));
    headers.append("Max-Forwards", "70");
    Request {
        method: Method::Ack,
        uri: remote_target
            .filter(|v| !v.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| platform_uri(cfg)),
        headers,
        body: Vec::new(),
    }
}

/// 构造设备侧结束广播的 BYE(对话内请求,CSeq = INVITE + 1)。
pub fn bye_broadcast(
    cfg: &DeviceConfig,
    ids: &BroadcastDialogIds,
    remote_tag: &str,
    remote_target: Option<&str>,
    local_host: &str,
    local_port: u16,
) -> Request {
    let mut headers = Headers::new();
    headers.append(
        "Via",
        format!(
            "SIP/2.0/{} {}:{};rport;branch={}",
            cfg.transport,
            local_host,
            local_port,
            rand_token("z9hG4bK")
        ),
    );
    headers.append(
        "From",
        format!("<{}>;tag={}", device_aor(cfg), ids.local_tag),
    );
    headers.append(
        "To",
        format!("<{}>;tag={remote_tag}", platform_uri(cfg)),
    );
    headers.append("Call-ID", ids.call_id.clone());
    headers.append("CSeq", format!("{} BYE", ids.cseq + 1));
    headers.append("Max-Forwards", "70");
    headers.append("User-Agent", "UVP-GB28181-Sim");
    Request {
        method: Method::Bye,
        uri: remote_target
            .filter(|v| !v.trim().is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| platform_uri(cfg)),
        headers,
        body: Vec::new(),
    }
}

/// 为入站请求构造 200 OK 响应。按 SIP 规则回显 Via/From/To/Call-ID/CSeq
/// (若 To 无 tag 则补一个随机 tag),用于应答平台的 OPTIONS / 简单 MESSAGE。
pub fn response_ok(request: &sip_core::Request) -> sip_core::Response {
    response_status(request, 200, "OK")
}

/// 为入站请求构造任意状态响应，并回显事务标识头。
pub fn response_status(
    request: &sip_core::Request,
    status: u16,
    reason: &str,
) -> sip_core::Response {
    response_status_tagged(request, status, reason, &rand_token(""))
}

/// 同 [`response_ok`],但当 To 无 tag 时用指定 `to_tag` 补(UAS 生成)。
///
/// 订阅场景需要:200 里的 To-tag 必须与后续对话内 NOTIFY 的 From-tag 一致,
/// 才能与平台的订阅对话匹配,故由调用方指定同一个 tag。
pub fn response_ok_tagged(request: &sip_core::Request, to_tag: &str) -> sip_core::Response {
    response_status_tagged(request, 200, "OK", to_tag)
}

/// 用调用方指定的 `to_tag` 构造状态响应。
///
/// 同一 INVITE 事务的**所有**响应(100 Trying 与最终 200/4xx/5xx/6xx)必须携带
/// 相同的 To-tag(RFC 3261 §8.2.6.2:一旦在早期响应里生成了 tag,后续响应必须沿用)。
/// 每次调用 `response_status` 都随机生成 tag 会让 100 与 200 的 tag 不一致,
/// 严格的平台会认为最终响应不属于同一会话而直接挂断,故由调用方生成一次并复用。
pub fn response_status_tagged(
    request: &sip_core::Request,
    status: u16,
    reason: &str,
    to_tag: &str,
) -> sip_core::Response {
    let mut headers = Headers::new();
    for via in request.headers.get_all("Via") {
        headers.append("Via", via.to_string());
    }
    if let Some(from) = request.headers.get("From") {
        headers.append("From", from.to_string());
    }
    if let Some(to) = request.headers.get("To") {
        if to.contains("tag=") {
            headers.append("To", to.to_string());
        } else {
            headers.append("To", format!("{to};tag={to_tag}"));
        }
    }
    if let Some(cid) = request.headers.call_id() {
        headers.append("Call-ID", cid.to_string());
    }
    if let Some(cseq) = request.headers.cseq() {
        headers.append("CSeq", cseq.to_string());
    }
    sip_core::Response {
        status,
        reason: reason.into(),
        headers,
        body: Vec::new(),
    }
}

/// 对话内 NOTIFY 所需的对话标识(从平台的 SUBSCRIBE 请求 + 本端 200 应答中提取)。
#[derive(Debug, Clone)]
pub struct NotifyDialog {
    /// 订阅对话 Call-ID(沿用 SUBSCRIBE 的)。
    pub call_id: String,
    /// 本端(设备)在 200 应答里生成的 To-tag,作为 NOTIFY 的 From-tag。
    pub local_tag: String,
    /// 平台侧完整 From 头值(如 `<sip:平台@域>;tag=xxx`),作为 NOTIFY 的 To。
    pub remote_from: String,
    /// 订阅事件包(Event 头,如 `Catalog` / `presence`);缺省回 `Catalog`。
    pub event: String,
    /// 订阅有效期(秒),写入 Subscription-State。
    pub expires: u32,
}

/// 构造对话内 NOTIFY 请求(设备 → 平台,承载 MANSCDP XML)。
///
/// 目录/报警订阅的变更通知须在 SUBSCRIBE 建立的对话内发送:沿用订阅 Call-ID,
/// From/To 相对 SUBSCRIBE 反转(本端为 From 带 local_tag,平台为 To),
/// 并带 `Event` 与 `Subscription-State: active;expires=N` 头。
#[allow(clippy::too_many_arguments)]
pub fn notify_in_dialog(
    cfg: &DeviceConfig,
    dialog: &NotifyDialog,
    cseq: u32,
    local_host: &str,
    local_port: u16,
    xml: &str,
) -> Request {
    let aor = device_aor(cfg);
    let mut headers = Headers::new();
    headers.append(
        "Via",
        format!(
            "SIP/2.0/{} {}:{};rport;branch={}",
            cfg.transport,
            local_host,
            local_port,
            rand_token("z9hG4bK")
        ),
    );
    // From = 本端设备(带本端 tag);To = 平台(沿用 SUBSCRIBE 的 From,含其 tag)。
    headers.append("From", format!("<{aor}>;tag={}", dialog.local_tag));
    headers.append("To", dialog.remote_from.clone());
    headers.append("Call-ID", dialog.call_id.clone());
    headers.append("CSeq", format!("{cseq} NOTIFY"));
    headers.append(
        "Contact",
        format!("<sip:{}@{}:{}>", cfg.device_id, local_host, local_port),
    );
    headers.append("Event", dialog.event.clone());
    headers.append(
        "Subscription-State",
        format!("active;expires={}", dialog.expires),
    );
    headers.append("Max-Forwards", "70");
    headers.append("Content-Type", "Application/MANSCDP+xml");
    Request {
        method: Method::Notify,
        uri: platform_uri(cfg),
        headers,
        body: encode_xml_body(xml, cfg.signaling_encoding),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::{DeviceId, Transport};

    fn cfg() -> DeviceConfig {
        use crate::device::DeviceInfo;
        DeviceConfig {
            device_id: DeviceId::new("34020000001320000001").unwrap(),
            username: "34020000001320000001".into(),
            password: "12345678".into(),
            server_host: "1.2.3.4".into(),
            server_port: 5060,
            server_id: "34020000002000000001".into(),
            server_domain: "3402000000".into(),
            transport: Transport::Udp,
            audio_transport: common::AudioTransport::Udp,
            register_expires_secs: 3_600,
            heartbeat_interval_secs: 60,
            heartbeat_fail_threshold: 3,
            catalog_page_size: None,
            channels: vec![],
            device_info: DeviceInfo {
                device_name: "Test".into(),
                manufacturer: "UVP".into(),
                model: "Sim".into(),
                firmware: "0.1".into(),
                hardware_version: None,
                installation_address: None,
                device_type: None,
            },
            video_source: None,
            media_profile: None,
            video_fps: 30,
            light_bitrate_kbps: None,
            gb_version: common::GbVersion::V2022,
            signaling_encoding: common::SignalingEncoding::Gb18030,
        }
    }

    #[test]
    fn 反向广播invite_带subject与sdp() {
        let ids = BroadcastDialogIds::new("34020000001320000001", "34020000002000000001");
        let sdp = "v=0\r\ns=Broadcast\r\n";
        let req = invite_broadcast(&cfg(), &ids, sdp, "5.6.7.8", 5070);
        let text = String::from_utf8(req.to_bytes()).unwrap();
        assert!(text.starts_with(
            "INVITE sip:34020000002000000001@1.2.3.4:5060 SIP/2.0\r\n"
        ));
        assert!(text.contains("From: <sip:34020000001320000001@3402000000>"));
        assert!(text.contains(";tag="));
        assert!(text.contains(&format!(
            "Subject: 34020000001320000001:{},34020000002000000001:0",
            ids.ssrc
        )));
        assert!(text.contains("Contact: <sip:34020000001320000001@5.6.7.8:5070>"));
        assert!(text.contains("CSeq: 1 INVITE"));
        assert!(text.contains("Content-Type: application/sdp"));
        assert!(text.ends_with(sdp));
    }

    #[test]
    fn 广播ack与bye_沿用对话标识() {
        let ids = BroadcastDialogIds::new("34020000001320000001", "34020000002000000001");
        let ack = ack_broadcast(
            &cfg(),
            &ids,
            "remotetag",
            Some("sip:34020000002000000001@9.9.9.9:5099"),
            "5.6.7.8",
            5070,
        );
        let ack_text = String::from_utf8(ack.to_bytes()).unwrap();
        assert!(ack_text.starts_with("ACK sip:34020000002000000001@9.9.9.9:5099 SIP/2.0"));
        assert!(ack_text.contains("tag=remotetag"));
        assert!(ack_text.contains("CSeq: 1 ACK"));

        let bye = bye_broadcast(
            &cfg(),
            &ids,
            "remotetag",
            None,
            "5.6.7.8",
            5070,
        );
        let bye_text = String::from_utf8(bye.to_bytes()).unwrap();
        assert!(bye_text.starts_with(
            "BYE sip:34020000002000000001@1.2.3.4:5060 SIP/2.0"
        ));
        assert!(bye_text.contains("CSeq: 2 BYE"));
        assert!(bye_text.contains("tag=remotetag"));
        assert!(bye_text.contains(&format!("Call-ID: {}", ids.call_id)));
    }

    #[test]
    fn register_含必备头() {
        let ids = DialogIds::new();
        let req = register(&cfg(), &ids, 1, "5.6.7.8", 5070, None, 3600);
        let text = String::from_utf8(req.to_bytes()).unwrap();
        assert!(text.starts_with("REGISTER sip:34020000002000000001@1.2.3.4:5060 SIP/2.0\r\n"));
        assert!(text.contains("From: <sip:34020000001320000001@3402000000>"));
        assert!(text.contains("X-GB-Ver: 3.0"));
        assert!(text.contains("branch=z9hG4bK"));
        assert!(text.contains("Expires: 3600"));
        assert!(text.contains("CSeq: 1 REGISTER"));
        assert!(!text.contains("Authorization"));
    }

    #[test]
    fn register_带鉴权() {
        let ids = DialogIds::new();
        let first = register(&cfg(), &ids, 1, "5.6.7.8", 5070, None, 3600);
        let authenticated = register(&cfg(), &ids, 2, "5.6.7.8", 5070, Some("Digest xxx"), 3600);
        let text = String::from_utf8(authenticated.to_bytes()).unwrap();
        assert!(text.contains("Authorization: Digest xxx"));
        assert!(text.contains("X-GB-Ver: 3.0"));
        assert!(text.contains("CSeq: 2 REGISTER"));
        assert_eq!(
            first.headers.get("Call-ID"),
            authenticated.headers.get("Call-ID")
        );
        assert_eq!(first.headers.get("From"), authenticated.headers.get("From"));
        assert_ne!(first.headers.get("Via"), authenticated.headers.get("Via"));
    }

    #[test]
    fn message_携带_xml_体() {
        let ids = DialogIds::new();
        let req = message_xml(&cfg(), &ids, 3, "5.6.7.8", 5070, "<Notify/>");
        let text = String::from_utf8(req.to_bytes()).unwrap();
        assert!(text.contains("Content-Type: Application/MANSCDP+xml"));
        assert!(text.contains("To: <sip:34020000002000000001@3402000000>"));
        assert!(text.contains("Content-Length: 9"));
        assert!(text.ends_with("<Notify/>"));
    }

    #[test]
    fn 中文编码_gb18030与utf8往返() {
        let xml =
            "<?xml version=\"1.0\" encoding=\"GB2312\"?>\n<Notify><Name>前门相机</Name></Notify>";
        // GB18030:声明改写为 GB18030,字节为 GB18030 编码,解码回原文。
        let g = encode_xml_body(xml, common::SignalingEncoding::Gb18030);
        assert!(g.windows(7).any(|w| w == b"GB18030"), "声明应含 GB18030");
        let back = decode_xml_body(&g, common::SignalingEncoding::Gb18030);
        assert!(back.contains("前门相机"), "GB18030 往返应还原中文");
        // GB18030 字节与 UTF-8 不同(证明真编码了,非直接塞 UTF-8)。
        assert_ne!(g, xml.replace("GB2312", "GB18030").into_bytes());
        // UTF-8:声明改 UTF-8,字节即 UTF-8。
        let u = encode_xml_body(xml, common::SignalingEncoding::Utf8);
        assert!(u.windows(5).any(|w| w == b"UTF-8"));
        assert!(decode_xml_body(&u, common::SignalingEncoding::Utf8).contains("前门相机"));
    }

    #[test]
    fn 中文编码_gb2312声明配_gbk_字节() {
        let xml =
            "<?xml version=\"1.0\" encoding=\"GB18030\"?>\n<Notify><Name>前门相机</Name></Notify>";
        let bytes = encode_xml_body(xml, common::SignalingEncoding::Gb2312);
        // 声明必须跟着编码走:2016 平台不认 GB18030 这个名字。
        assert!(
            bytes.windows(6).any(|w| w == b"GB2312"),
            "GB2312 出站声明应写 GB2312"
        );
        assert!(!bytes.windows(7).any(|w| w == b"GB18030"));
        // 字节不是 UTF-8:否则等于声明与字节不一致,平台按 GBK 解会乱码。
        assert_ne!(bytes, xml.replace("GB18030", "GB2312").into_bytes());
        assert!(
            !bytes.windows(3).any(|w| w == "前".as_bytes()),
            "中文不应以 UTF-8 三字节形式出现"
        );
        // 常用字下 GBK 与 GB18030 字节一致,故按任一解码都能还原。
        assert!(decode_xml_body(&bytes, common::SignalingEncoding::Gb2312).contains("前门相机"));
        assert!(decode_xml_body(&bytes, common::SignalingEncoding::Gb18030).contains("前门相机"));
    }

    #[test]
    fn 入站按报文自身声明解码而非配置() {
        // 本端配 UTF-8,平台按 2022 发 GB18030:必须按声明解,否则整段乱码。
        let xml = "<?xml version=\"1.0\" encoding=\"GB18030\"?>\n<Notify><Name>前门相机</Name></Notify>";
        let bytes = encode_xml_body(xml, common::SignalingEncoding::Gb18030);
        let text = decode_xml_body(&bytes, common::SignalingEncoding::Utf8);
        assert!(text.contains("前门相机"), "应按报文声明解码,实际:{text}");

        // 反向:本端配 GB2312,平台发 UTF-8。
        let utf = encode_xml_body(xml, common::SignalingEncoding::Utf8);
        let text = decode_xml_body(&utf, common::SignalingEncoding::Gb2312);
        assert!(text.contains("前门相机"), "应按 UTF-8 声明解码,实际:{text}");
    }

    #[test]
    fn 无声明时回退配置编码() {
        let xml = "<Notify><Name>前门相机</Name></Notify>";
        let bytes = encode_xml_body(xml, common::SignalingEncoding::Gb18030);
        let text = decode_xml_body(&bytes, common::SignalingEncoding::Gb18030);
        assert!(text.contains("前门相机"));
    }

    #[test]
    fn 正文里的_encoding_字样不被误认为声明() {
        // 无 prolog,正文里恰好带 encoding="UTF-8":不能被当成声明去按 UTF-8 解 GBK 字节,
        // 也不能被声明改写逻辑改掉(它只是描述字段里的一个属性)。
        let xml = "<Notify><Desc encoding=\"UTF-8\">前门相机</Desc></Notify>";
        let bytes = encode_xml_body(xml, common::SignalingEncoding::Gb2312);
        let text = decode_xml_body(&bytes, common::SignalingEncoding::Gb2312);
        assert!(text.contains("前门相机"), "实际:{text}");
        assert!(
            text.contains("encoding=\"UTF-8\""),
            "正文属性不应被声明改写波及,实际:{text}"
        );
    }

    #[test]
    fn 声明改写只落在_prolog() {
        // 有声明且正文也带同名属性:声明的值要改,正文的值不能动。
        let xml = concat!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
            "<Notify><Desc encoding=\"UTF-8\">前门相机</Desc></Notify>"
        );
        let fixed = super::rewrite_xml_encoding(xml, "GB2312");
        assert!(fixed.starts_with("<?xml version=\"1.0\" encoding=\"GB2312\"?>"));
        assert!(fixed.contains("<Desc encoding=\"UTF-8\">"));
        // 只有 base 一处被换掉:UTF-8 应当还剩一处(正文属性)。
        assert_eq!(fixed.matches("UTF-8").count(), 1);
    }

    #[test]
    fn 对话内_notify_含事件与订阅状态头() {
        let dialog = NotifyDialog {
            call_id: "sub-call-xyz@plat".into(),
            local_tag: "devtag123".into(),
            remote_from: "<sip:34020000002000000001@34020000002000000001>;tag=plat99".into(),
            event: "Catalog".into(),
            expires: 3600,
        };
        let req = notify_in_dialog(&cfg(), &dialog, 7, "5.6.7.8", 5070, "<Notify/>");
        let text = String::from_utf8(req.to_bytes()).unwrap();
        assert!(text.starts_with("NOTIFY sip:34020000002000000001@1.2.3.4:5060 SIP/2.0\r\n"));
        // 沿用订阅 Call-ID;From 带本端 tag;To 为平台 From(带其 tag)。
        assert!(text.contains("Call-ID: sub-call-xyz@plat"));
        assert!(text.contains(";tag=devtag123"));
        assert!(text.contains("tag=plat99"));
        assert!(text.contains("CSeq: 7 NOTIFY"));
        assert!(text.contains("Event: Catalog"));
        assert!(text.contains("Subscription-State: active;expires=3600"));
    }

    #[test]
    fn register_版本头跟随协议版本() {
        let ids = DialogIds::new();
        let mut config = cfg();
        config.gb_version = common::GbVersion::V2016;
        let v2016 = register(&config, &ids, 1, "5.6.7.8", 5070, None, 3600);
        assert_eq!(v2016.headers.get("X-GB-Ver"), Some("2.0"));

        config.gb_version = common::GbVersion::V2022;
        let v2022 = register(&config, &ids, 2, "5.6.7.8", 5070, None, 0);
        assert_eq!(v2022.headers.get("X-GB-Ver"), Some("3.0"));
    }

    #[test]
    fn 空平台id保持旧server_domain目标语义() {
        let ids = DialogIds::new();
        let mut config = cfg();
        config.server_id.clear();
        config.server_domain = "34020000002000000001".into();

        let register = register(&config, &ids, 1, "5.6.7.8", 5070, None, 3600);
        let message = message_xml(&config, &ids, 2, "5.6.7.8", 5070, "<Notify/>");
        assert_eq!(register.uri, "sip:34020000002000000001@1.2.3.4:5060");
        assert_eq!(message.uri, register.uri);
        assert_eq!(
            message.headers.get("To"),
            Some("<sip:34020000002000000001@34020000002000000001>")
        );
    }
}
