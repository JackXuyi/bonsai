//! URL validation kernel (plan §3.2 SSRF gate).
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};

use url::Url;

use super::WebError;


/// The one gate: initial URL AND every redirect hop pass through here.
pub fn validate_url(raw: &str) -> Result<Url, WebError> {
    let url = Url::parse(raw.trim()).map_err(|e| WebError::bad_url(&e.to_string()))?;
    match url.scheme() {
        "http" | "https" => {}
        s => return Err(WebError::bad_scheme(s)),
    }
    // 主机门优先于端口门：环回/私网是深层违规，不该被表层的端口错误码
    // 掩盖（也保证内核拒绝语义的确定性）。
    let host = url.host().ok_or_else(|| WebError::bad_url("缺少主机名"))?;
    let port = url
        .port_or_known_default()
        .unwrap_or(if url.scheme() == "https" { 443 } else { 80 });
    host_allows(&host, port)?;
    // 显式端口白名单（缺省端口 scheme 决定，天然合法）。
    if let Some(p) = url.port() {
        if p != 80 && p != 443 {
            return Err(WebError::bad_port(p));
        }
    }
    Ok(url)
}

/// Host gate: literal loopback names, literal private IPs, and post-DNS
/// resolution checks (every resolved record must be public). `url::Host`
/// 区分 IPv4/IPv6 字面量与域名——字面量零 DNS 直接裁决。
fn host_allows(host: &url::Host<&str>, port: u16) -> Result<(), WebError> {
    match host {
        url::Host::Ipv4(ip) => ip_public(&IpAddr::V4(*ip), &ip.to_string()),
        url::Host::Ipv6(ip) => ip_public(&IpAddr::V6(*ip), &ip.to_string()),
        url::Host::Domain(d) => {
            let lower = d.trim_end_matches('.').to_lowercase();
            if lower == "localhost" || lower.ends_with(".localhost") {
                return Err(WebError::private_host(d));
            }
            // RFC 6761 特殊用途 TLD：永不解析、不触网——避免本机 DNS
            // 劫持（如落到 198.18/15 基准网段）把「解析失败」误判成私网。
            if is_special_use_unresolvable(&lower) {
                return Err(WebError::offline(format!("特殊用途域名不可解析：{d}")));
            }
            // 域名：解析出每个记录都必须是公网地址（基础 DNS rebinding 防御）。
            let ips: Vec<IpAddr> = (lower.as_str(), port)
                .to_socket_addrs()
                .map_err(|e| WebError::offline(format!("无法解析主机 {d}（{e}）")))?
                .map(|a| a.ip())
                .collect();
            if ips.is_empty() {
                return Err(WebError::offline(format!("无法解析主机 {d}（无地址记录）")));
            }
            for ip in ips {
                ip_public(&ip, d)?;
            }
            Ok(())
        }
    }
}

/// Public-IP verdict. Denylist covers loopback / RFC1918 / link-local /
/// CGNAT(100.64/10) / unspecified / broadcast, and the IPv6 counterparts
/// (::1, ::, fc00::/7, fe80::/10) plus the ::/96 compatibility residue and
/// IPv4-mapped addresses (checked through the v4 rule).
fn ip_public(ip: &IpAddr, host: &str) -> Result<(), WebError> {
    let ok = match ip {
        IpAddr::V4(v4) => v4_public(*v4),
        IpAddr::V6(v6) => {
            let seg = v6.segments();
            if v6.is_loopback() || v6.is_unspecified() {
                false
            } else if let Some(v4) = v6.to_ipv4_mapped() {
                v4_public(v4)
            } else if seg[..6].iter().all(|&s| s == 0) {
                // ::/96 IPv4-compatible 残留段（除已处理的环回/未指定/映射）：
                // 现代网络不该出现，出现即拒绝。
                false
            } else {
                !(((seg[0] >> 8) & 0xfe) == 0xfc || (0xfe80..=0xfebf).contains(&seg[0]))
            }
        }
    };
    if ok {
        Ok(())
    } else {
        Err(WebError::private_host(host))
    }
}

/// `.invalid` / `.test` / `.example`（及恰好等于这些标签）按 RFC 6761
/// 保证不可解析；内核短路为 offline，单测与生产都不依赖本机 DNS。
fn is_special_use_unresolvable(host: &str) -> bool {
    matches!(host, "invalid" | "test" | "example")
        || host.ends_with(".invalid")
        || host.ends_with(".test")
        || host.ends_with(".example")
}

fn v4_public(v4: Ipv4Addr) -> bool {
    let o = v4.octets();
    !(v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        // CGNAT 100.64/10（运营商级 NAT，内网性质）
        || (o[0] == 100 && (64..=127).contains(&o[1]))
        // 保留/基准测试段：公网语义上不该被用户访问
        || (o[0] == 192 && o[1] == 0 && o[2] == 2)
        || (o[0] == 198 && (o[1] == 18 || o[1] == 19))
        || (o[0] == 192 && o[1] == 88 && o[2] == 99))
}
