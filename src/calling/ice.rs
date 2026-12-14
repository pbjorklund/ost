//! ICE implementation — candidate parsing, STUN binding, connectivity checks.
//!
//! Implements enough of RFC 5389 (STUN) and RFC 8445 (ICE) for direct UDP
//! connectivity with the remote peer:
//! 1. Parse ICE candidates from remote SDP offer
//! 2. Build/parse STUN Binding Request/Response with full attributes
//! 3. Perform ICE connectivity checks with MESSAGE-INTEGRITY + FINGERPRINT
//! 4. Gather local host and server-reflexive candidates
//! 5. IceAgent orchestrates the check workflow

use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use hmac::{Hmac, KeyInit, Mac};
use sha1::Sha1;
use tokio::net::UdpSocket;

type HmacSha1 = Hmac<Sha1>;

// ---------------------------------------------------------------------------
// Constants
// ---------------------------------------------------------------------------

/// STUN magic cookie (RFC 5389).
const MAGIC_COOKIE: u32 = 0x2112A442;

/// STUN message types.
const BINDING_REQUEST: u16 = 0x0001;
const BINDING_RESPONSE: u16 = 0x0101;

/// STUN attribute types.
const ATTR_MAPPED_ADDRESS: u16 = 0x0001;
const ATTR_USERNAME: u16 = 0x0006;
const ATTR_MESSAGE_INTEGRITY: u16 = 0x0008;
const ATTR_XOR_MAPPED_ADDRESS: u16 = 0x0020;
const ATTR_FINGERPRINT: u16 = 0x8028;
const ATTR_PRIORITY: u16 = 0x0024;
const ATTR_USE_CANDIDATE: u16 = 0x0025;
const ATTR_ICE_CONTROLLED: u16 = 0x8029;
const ATTR_ICE_CONTROLLING: u16 = 0x802A;

/// STUN header size (type + length + magic + transaction ID).
const STUN_HEADER_SIZE: usize = 20;

/// FINGERPRINT XOR constant per RFC 5389.
const FINGERPRINT_XOR: u32 = 0x5354554e;

/// Default public STUN server for server-reflexive candidate gathering.
pub const DEFAULT_STUN_SERVER: &str = "stun.l.google.com:19302";

/// ICE connectivity check timeout per attempt.
const CHECK_TIMEOUT: Duration = Duration::from_millis(500);

/// Maximum retry count for connectivity checks.
const CHECK_MAX_RETRIES: u32 = 3;

// ---------------------------------------------------------------------------
// CRC-32 (IEEE 802.3) — needed for STUN FINGERPRINT attribute.
// Implemented inline to avoid adding a dependency for 50 lines of code.
// ---------------------------------------------------------------------------

/// CRC-32 lookup table (IEEE polynomial 0xEDB88320, reflected).
const CRC32_TABLE: [u32; 256] = {
    let mut table = [0u32; 256];
    let mut i = 0u32;
    while i < 256 {
        let mut crc = i;
        let mut j = 0;
        while j < 8 {
            if crc & 1 != 0 {
                crc = (crc >> 1) ^ 0xEDB88320;
            } else {
                crc >>= 1;
            }
            j += 1;
        }
        table[i as usize] = crc;
        i += 1;
    }
    table
};

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFFFFFFu32;
    for &byte in data {
        let idx = ((crc ^ byte as u32) & 0xFF) as usize;
        crc = (crc >> 8) ^ CRC32_TABLE[idx];
    }
    crc ^ 0xFFFFFFFF
}

// ---------------------------------------------------------------------------
// ICE candidate types (unchanged from original)
// ---------------------------------------------------------------------------

/// ICE candidate type.
#[derive(Debug, Clone, PartialEq)]
pub enum CandidateType {
    Host,
    ServerReflexive,
    Relay,
}

/// ICE transport protocol.
#[derive(Debug, Clone, PartialEq)]
pub enum Transport {
    Udp,
    TcpActive,
    TcpPassive,
}

/// Parsed ICE candidate from SDP.
#[derive(Debug, Clone)]
pub struct IceCandidate {
    pub foundation: String,
    pub component: u8,
    pub transport: Transport,
    pub priority: u32,
    pub address: String,
    pub port: u16,
    pub candidate_type: CandidateType,
    /// For srflx/relay: the related address.
    pub raddr: Option<String>,
    pub rport: Option<u16>,
}

impl IceCandidate {
    /// The candidate's address and port: IPv4 or IPv6 (`SocketAddr::new`,
    /// as "addr:port" text is no address for IPv6); `None` for a name.
    pub fn socket_addr(&self) -> Option<SocketAddr> {
        let ip: std::net::IpAddr = self
            .address
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse()
            .ok()?;
        Some(SocketAddr::new(ip, self.port))
    }

    /// Format this candidate as an SDP `a=candidate:` line (without the `a=` prefix).
    pub fn to_sdp_line(&self) -> String {
        let transport_str = match self.transport {
            Transport::Udp => "UDP",
            Transport::TcpActive => "TCP-ACT",
            Transport::TcpPassive => "TCP-PASS",
        };
        let type_str = match self.candidate_type {
            CandidateType::Host => "host",
            CandidateType::ServerReflexive => "srflx",
            CandidateType::Relay => "relay",
        };
        let mut line = format!(
            "candidate:{} {} {} {} {} {} typ {}",
            self.foundation,
            self.component,
            transport_str,
            self.priority,
            self.address,
            self.port,
            type_str
        );
        if let (Some(ra), Some(rp)) = (&self.raddr, self.rport) {
            line.push_str(&format!(" raddr {} rport {}", ra, rp));
        }
        line
    }
}

/// ICE credentials (ufrag + pwd).
#[derive(Debug, Clone)]
pub struct IceCredentials {
    pub ufrag: String,
    pub pwd: String,
}

// ---------------------------------------------------------------------------
// Candidate parsing (unchanged from original)
// ---------------------------------------------------------------------------

/// Parse an `a=candidate:` line from SDP into an IceCandidate.
pub fn parse_candidate(line: &str) -> Result<IceCandidate> {
    let line = line.trim();
    let Some(content) = line
        .strip_prefix("a=candidate:")
        .or_else(|| line.strip_prefix("candidate:"))
    else {
        bail!("not a candidate line: {}", line);
    };

    let parts: Vec<&str> = content.split_whitespace().collect();
    if parts.len() < 7 {
        bail!("candidate line too short: {}", line);
    }

    let foundation = parts[0].to_string();
    let component: u8 = parts[1].parse().context("bad component")?;

    let transport = match parts[2].to_uppercase().as_str() {
        "UDP" => Transport::Udp,
        "TCP-ACT" => Transport::TcpActive,
        "TCP-PASS" => Transport::TcpPassive,
        other => bail!("unsupported transport: {}", other),
    };

    let priority: u32 = parts[3].parse().context("bad priority")?;
    let address = parts[4].to_string();
    let port: u16 = parts[5].parse().context("bad port")?;

    if parts[6] != "typ" {
        bail!("expected 'typ' keyword at position 6, got: {}", parts[6]);
    }

    let candidate_type = if parts.len() > 7 {
        match parts[7] {
            "host" => CandidateType::Host,
            "srflx" => CandidateType::ServerReflexive,
            "relay" => CandidateType::Relay,
            other => bail!("unknown candidate type: {}", other),
        }
    } else {
        bail!("missing candidate type");
    };

    let mut raddr = None;
    let mut rport = None;
    let mut i = 8;
    while i < parts.len() {
        match parts[i] {
            "raddr" if i + 1 < parts.len() => {
                raddr = Some(parts[i + 1].to_string());
                i += 2;
            }
            "rport" if i + 1 < parts.len() => {
                rport = Some(parts[i + 1].parse().context("bad rport")?);
                i += 2;
            }
            _ => {
                i += 1;
            }
        }
    }

    Ok(IceCandidate {
        foundation,
        component,
        transport,
        priority,
        address,
        port,
        candidate_type,
        raddr,
        rport,
    })
}

/// Parse all ICE candidates from an SDP string (audio section only).
pub fn parse_candidates_from_sdp(sdp: &str) -> Vec<IceCandidate> {
    parse_candidates_from_sdp_section(sdp, "audio")
}

/// Parse all ICE candidates from a specific SDP media section.
pub fn parse_candidates_from_sdp_section(sdp: &str, section_type: &str) -> Vec<IceCandidate> {
    let mut candidates = Vec::new();
    let mut in_target = false;
    let prefix = format!("m={}", section_type);

    for line in sdp.lines() {
        let line = line.trim();
        if line.starts_with(&prefix) {
            in_target = true;
        } else if line.starts_with("m=") {
            in_target = false;
        }

        if in_target
            && line.starts_with("a=candidate:")
            && let Ok(c) = parse_candidate(line)
        {
            candidates.push(c);
        }
    }

    candidates
}

/// Select the best remote candidate for direct UDP connectivity (no STUN
/// check). Only IPv4: the legacy media sessions bind an IPv4 socket, which
/// can't send to an IPv6 candidate.
pub fn select_remote_candidate(candidates: &[IceCandidate]) -> Option<SocketAddr> {
    let mut udp_rtp: Vec<&IceCandidate> = candidates
        .iter()
        .filter(|c| c.transport == Transport::Udp && c.component == 1)
        .collect();

    udp_rtp.sort_by_key(|c| std::cmp::Reverse(c.priority));

    for candidate in udp_rtp {
        if let Some(addr) = candidate.socket_addr().filter(SocketAddr::is_ipv4) {
            return Some(addr);
        }
    }

    None
}

// ---------------------------------------------------------------------------
// STUN message building and parsing (RFC 5389)
// ---------------------------------------------------------------------------

/// Generate a random 12-byte STUN transaction ID.
pub fn generate_transaction_id() -> [u8; 12] {
    let id1 = uuid::Uuid::new_v4();
    let id2 = uuid::Uuid::new_v4();
    let b1 = id1.as_bytes();
    let b2 = id2.as_bytes();
    let mut txn = [0u8; 12];
    txn[..8].copy_from_slice(&b1[..8]);
    txn[8..12].copy_from_slice(&b2[..4]);
    txn
}

/// Build a minimal STUN Binding Request (header only, no attributes).
pub fn build_stun_binding_request(transaction_id: &[u8; 12]) -> Vec<u8> {
    let mut buf = Vec::with_capacity(STUN_HEADER_SIZE);
    buf.extend_from_slice(&BINDING_REQUEST.to_be_bytes());
    buf.extend_from_slice(&0u16.to_be_bytes()); // length = 0
    buf.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    buf.extend_from_slice(transaction_id);
    buf
}

/// Build a STUN Binding Request with USERNAME, MESSAGE-INTEGRITY, and FINGERPRINT
/// for ICE connectivity checks.
///
/// `username` is `{remote_ufrag}:{local_ufrag}`.
/// `key` is the remote ICE password (used as HMAC-SHA1 key for MESSAGE-INTEGRITY).
/// `priority` is the local candidate priority to advertise.
/// `controlling` indicates whether we are the controlling agent.
/// `tie_breaker` is a 64-bit random value for tie-breaking.
pub fn build_ice_binding_request(
    transaction_id: &[u8; 12],
    username: &str,
    key: &[u8],
    priority: u32,
    controlling: bool,
    tie_breaker: u64,
) -> Vec<u8> {
    // Start with header (length placeholder)
    let mut buf = Vec::with_capacity(128);
    buf.extend_from_slice(&BINDING_REQUEST.to_be_bytes());
    buf.extend_from_slice(&0u16.to_be_bytes()); // length placeholder
    buf.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    buf.extend_from_slice(transaction_id);

    // USERNAME attribute
    append_stun_attr_string(&mut buf, ATTR_USERNAME, username);

    // PRIORITY attribute (4 bytes)
    append_stun_attr(&mut buf, ATTR_PRIORITY, &priority.to_be_bytes());

    // ICE-CONTROLLING or ICE-CONTROLLED (8 bytes)
    if controlling {
        append_stun_attr(&mut buf, ATTR_ICE_CONTROLLING, &tie_breaker.to_be_bytes());
        // USE-CANDIDATE: nominate this pair (aggressive nomination)
        append_stun_attr(&mut buf, ATTR_USE_CANDIDATE, &[]);
    } else {
        append_stun_attr(&mut buf, ATTR_ICE_CONTROLLED, &tie_breaker.to_be_bytes());
    }

    // MESSAGE-INTEGRITY: HMAC-SHA1 over the message up to (but not including) this attribute.
    // Per RFC 5389: the length field in the header must include the MESSAGE-INTEGRITY
    // attribute (type 2 + length 2 + value 20 = 24 bytes).
    let mi_offset = buf.len();
    let mi_length = (mi_offset - STUN_HEADER_SIZE + 24) as u16;
    buf[2..4].copy_from_slice(&mi_length.to_be_bytes());

    let mut mac = HmacSha1::new_from_slice(key).expect("HMAC key length is valid");
    mac.update(&buf);
    let hmac_result = mac.finalize().into_bytes();
    append_stun_attr(&mut buf, ATTR_MESSAGE_INTEGRITY, &hmac_result[..20]);

    // FINGERPRINT: CRC-32 of everything up to (but not including) this attribute,
    // XOR'd with 0x5354554e. The header length must include the FINGERPRINT attr (8 bytes).
    let fp_offset = buf.len();
    let fp_length = (fp_offset - STUN_HEADER_SIZE + 8) as u16;
    buf[2..4].copy_from_slice(&fp_length.to_be_bytes());

    let crc = crc32(&buf);
    let fingerprint = crc ^ FINGERPRINT_XOR;
    append_stun_attr(&mut buf, ATTR_FINGERPRINT, &fingerprint.to_be_bytes());

    buf
}

/// Build a STUN Binding Success Response with XOR-MAPPED-ADDRESS.
pub fn build_binding_response(
    transaction_id: &[u8; 12],
    mapped_addr: SocketAddr,
    key: Option<&[u8]>,
) -> Vec<u8> {
    let mut buf = Vec::with_capacity(64);
    buf.extend_from_slice(&BINDING_RESPONSE.to_be_bytes());
    buf.extend_from_slice(&0u16.to_be_bytes()); // length placeholder
    buf.extend_from_slice(&MAGIC_COOKIE.to_be_bytes());
    buf.extend_from_slice(transaction_id);

    // XOR-MAPPED-ADDRESS
    let xma = encode_xor_mapped_address(mapped_addr, transaction_id);
    append_stun_attr(&mut buf, ATTR_XOR_MAPPED_ADDRESS, &xma);

    if let Some(key) = key {
        // MESSAGE-INTEGRITY
        let mi_offset = buf.len();
        let mi_length = (mi_offset - STUN_HEADER_SIZE + 24) as u16;
        buf[2..4].copy_from_slice(&mi_length.to_be_bytes());

        let mut mac = HmacSha1::new_from_slice(key).expect("HMAC key length is valid");
        mac.update(&buf);
        let hmac_result = mac.finalize().into_bytes();
        append_stun_attr(&mut buf, ATTR_MESSAGE_INTEGRITY, &hmac_result[..20]);

        // FINGERPRINT
        let fp_offset = buf.len();
        let fp_length = (fp_offset - STUN_HEADER_SIZE + 8) as u16;
        buf[2..4].copy_from_slice(&fp_length.to_be_bytes());

        let crc = crc32(&buf);
        let fingerprint = crc ^ FINGERPRINT_XOR;
        append_stun_attr(&mut buf, ATTR_FINGERPRINT, &fingerprint.to_be_bytes());
    } else {
        // Update length without integrity/fingerprint
        let attr_len = (buf.len() - STUN_HEADER_SIZE) as u16;
        buf[2..4].copy_from_slice(&attr_len.to_be_bytes());
    }

    buf
}

/// Check if a received UDP packet is a STUN message (any type).
pub fn is_stun_message(data: &[u8]) -> bool {
    if data.len() < STUN_HEADER_SIZE {
        return false;
    }
    // First two bits must be 0, magic cookie must match.
    let first_byte = data[0];
    if first_byte & 0xC0 != 0 {
        return false;
    }
    let magic = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
    magic == MAGIC_COOKIE
}

/// Check if a received UDP packet is a STUN Binding Success Response.
pub fn is_stun_response(data: &[u8]) -> bool {
    if data.len() < STUN_HEADER_SIZE {
        return false;
    }
    let msg_type = u16::from_be_bytes([data[0], data[1]]);
    let magic = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
    msg_type == BINDING_RESPONSE && magic == MAGIC_COOKIE
}

/// Check if a received UDP packet is a STUN Binding Request.
pub fn is_stun_request(data: &[u8]) -> bool {
    if data.len() < STUN_HEADER_SIZE {
        return false;
    }
    let msg_type = u16::from_be_bytes([data[0], data[1]]);
    let magic = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
    msg_type == BINDING_REQUEST && magic == MAGIC_COOKIE
}

/// A STUN request's USERNAME (ICE: `<receiver ufrag>:<sender ufrag>`).
pub fn username(data: &[u8]) -> Option<String> {
    if !is_stun_message(data) {
        return None;
    }
    let msg_len = u16::from_be_bytes([data[2], data[3]]) as usize;
    let end = std::cmp::min(STUN_HEADER_SIZE + msg_len, data.len());
    let mut pos = STUN_HEADER_SIZE;
    while pos + 4 <= end {
        let attr_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let attr_len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        let start = pos + 4;
        if start + attr_len > end {
            break;
        }
        if attr_type == ATTR_USERNAME {
            return String::from_utf8(data[start..start + attr_len].to_vec()).ok();
        }
        pos = start + ((attr_len + 3) & !3);
    }
    None
}

/// Whether an ICE check came from the peer whose ufrag is `remote_ufrag`
/// (its USERNAME's sender part). A call that rang several devices gets
/// checks from each one that sent an early answer; only the one that
/// accepted is the call's peer. An empty `remote_ufrag` takes any check.
pub fn check_is_from(data: &[u8], remote_ufrag: &str) -> bool {
    remote_ufrag.is_empty()
        || username(data)
            .and_then(|u| u.split_once(':').map(|(_, from)| from == remote_ufrag))
            .unwrap_or(false)
}

/// Extract the transaction ID from a STUN message.
pub fn get_transaction_id(data: &[u8]) -> Option<[u8; 12]> {
    if data.len() < STUN_HEADER_SIZE {
        return None;
    }
    let mut txn = [0u8; 12];
    txn.copy_from_slice(&data[8..20]);
    Some(txn)
}

/// Parse a STUN Binding Response and extract the XOR-MAPPED-ADDRESS.
pub fn parse_binding_response(data: &[u8]) -> Option<SocketAddr> {
    if data.len() < STUN_HEADER_SIZE {
        return None;
    }
    let msg_type = u16::from_be_bytes([data[0], data[1]]);
    if msg_type != BINDING_RESPONSE {
        return None;
    }
    let magic = u32::from_be_bytes([data[4], data[5], data[6], data[7]]);
    if magic != MAGIC_COOKIE {
        return None;
    }

    let txn_id = &data[8..20];
    let msg_len = u16::from_be_bytes([data[2], data[3]]) as usize;
    let attrs_end = std::cmp::min(STUN_HEADER_SIZE + msg_len, data.len());

    let mut pos = STUN_HEADER_SIZE;
    while pos + 4 <= attrs_end {
        let attr_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let attr_len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        let attr_start = pos + 4;
        let attr_end = attr_start + attr_len;

        if attr_end > attrs_end {
            break;
        }

        if attr_type == ATTR_XOR_MAPPED_ADDRESS {
            return decode_xor_mapped_address(&data[attr_start..attr_end], txn_id);
        }

        // Also handle MAPPED-ADDRESS as fallback
        if attr_type == ATTR_MAPPED_ADDRESS {
            return decode_mapped_address(&data[attr_start..attr_end]);
        }

        // Advance to next attribute (padded to 4-byte boundary)
        pos = attr_start + ((attr_len + 3) & !3);
    }

    None
}

/// Verify MESSAGE-INTEGRITY of a received STUN message.
pub fn verify_message_integrity(data: &[u8], key: &[u8]) -> bool {
    if data.len() < STUN_HEADER_SIZE {
        return false;
    }

    let msg_len = u16::from_be_bytes([data[2], data[3]]) as usize;
    let attrs_end = std::cmp::min(STUN_HEADER_SIZE + msg_len, data.len());

    // Find MESSAGE-INTEGRITY attribute
    let mut pos = STUN_HEADER_SIZE;
    while pos + 4 <= attrs_end {
        let attr_type = u16::from_be_bytes([data[pos], data[pos + 1]]);
        let attr_len = u16::from_be_bytes([data[pos + 2], data[pos + 3]]) as usize;
        let attr_start = pos + 4;

        if attr_type == ATTR_MESSAGE_INTEGRITY && attr_len == 20 {
            let attr_end = attr_start + 20;
            if attr_end > data.len() {
                return false;
            }
            let received_hmac = &data[attr_start..attr_end];

            // Compute HMAC over header + attributes up to MESSAGE-INTEGRITY.
            // Adjust length field to include MESSAGE-INTEGRITY but not FINGERPRINT.
            let mut check_buf = data[..pos].to_vec();
            let adjusted_len = (pos - STUN_HEADER_SIZE + 24) as u16;
            check_buf[2..4].copy_from_slice(&adjusted_len.to_be_bytes());

            let mut mac = HmacSha1::new_from_slice(key).expect("HMAC key length is valid");
            mac.update(&check_buf);
            // Compared in constant time (a timing leak would let a guesser
            // learn the HMAC byte by byte).
            return mac.verify_slice(received_hmac).is_ok();
        }

        pos = attr_start + ((attr_len + 3) & !3);
    }

    false
}

// ---------------------------------------------------------------------------
// STUN attribute helpers
// ---------------------------------------------------------------------------

/// Append a STUN attribute with raw value bytes (handles 4-byte padding).
fn append_stun_attr(buf: &mut Vec<u8>, attr_type: u16, value: &[u8]) {
    buf.extend_from_slice(&attr_type.to_be_bytes());
    buf.extend_from_slice(&(value.len() as u16).to_be_bytes());
    buf.extend_from_slice(value);
    // Pad to 4-byte boundary
    let pad = (4 - (value.len() % 4)) % 4;
    for _ in 0..pad {
        buf.push(0);
    }
}

/// Append a STUN attribute with a UTF-8 string value.
fn append_stun_attr_string(buf: &mut Vec<u8>, attr_type: u16, value: &str) {
    append_stun_attr(buf, attr_type, value.as_bytes());
}

/// Encode a SocketAddr as XOR-MAPPED-ADDRESS value bytes.
fn encode_xor_mapped_address(addr: SocketAddr, transaction_id: &[u8; 12]) -> Vec<u8> {
    let mut val = Vec::new();
    val.push(0); // reserved
    match addr.ip() {
        IpAddr::V4(ip) => {
            val.push(0x01); // family: IPv4
            let xport = addr.port() ^ (MAGIC_COOKIE >> 16) as u16;
            val.extend_from_slice(&xport.to_be_bytes());
            let ip_bytes = ip.octets();
            let cookie_bytes = MAGIC_COOKIE.to_be_bytes();
            for i in 0..4 {
                val.push(ip_bytes[i] ^ cookie_bytes[i]);
            }
        }
        IpAddr::V6(ip) => {
            val.push(0x02); // family: IPv6
            let xport = addr.port() ^ (MAGIC_COOKIE >> 16) as u16;
            val.extend_from_slice(&xport.to_be_bytes());
            let ip_bytes = ip.octets();
            let mut xor_key = [0u8; 16];
            xor_key[..4].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
            xor_key[4..16].copy_from_slice(transaction_id);
            for i in 0..16 {
                val.push(ip_bytes[i] ^ xor_key[i]);
            }
        }
    }
    val
}

/// Decode XOR-MAPPED-ADDRESS attribute value.
fn decode_xor_mapped_address(value: &[u8], transaction_id: &[u8]) -> Option<SocketAddr> {
    if value.len() < 4 {
        return None;
    }
    let family = value[1];
    let xport = u16::from_be_bytes([value[2], value[3]]);
    let port = xport ^ (MAGIC_COOKIE >> 16) as u16;

    match family {
        0x01 if value.len() >= 8 => {
            // IPv4
            let cookie = MAGIC_COOKIE.to_be_bytes();
            let ip = Ipv4Addr::new(
                value[4] ^ cookie[0],
                value[5] ^ cookie[1],
                value[6] ^ cookie[2],
                value[7] ^ cookie[3],
            );
            Some(SocketAddr::new(IpAddr::V4(ip), port))
        }
        0x02 if value.len() >= 20 => {
            // IPv6
            let mut xor_key = [0u8; 16];
            xor_key[..4].copy_from_slice(&MAGIC_COOKIE.to_be_bytes());
            if transaction_id.len() >= 12 {
                xor_key[4..16].copy_from_slice(&transaction_id[..12]);
            }
            let mut octets = [0u8; 16];
            for i in 0..16 {
                octets[i] = value[4 + i] ^ xor_key[i];
            }
            let ip = std::net::Ipv6Addr::from(octets);
            Some(SocketAddr::new(IpAddr::V6(ip), port))
        }
        _ => None,
    }
}

/// Decode MAPPED-ADDRESS attribute value (no XOR).
fn decode_mapped_address(value: &[u8]) -> Option<SocketAddr> {
    if value.len() < 4 {
        return None;
    }
    let family = value[1];
    let port = u16::from_be_bytes([value[2], value[3]]);

    match family {
        0x01 if value.len() >= 8 => {
            let ip = Ipv4Addr::new(value[4], value[5], value[6], value[7]);
            Some(SocketAddr::new(IpAddr::V4(ip), port))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------
// ICE candidate gathering
// ---------------------------------------------------------------------------

/// Gather host candidates from the local socket's bound address.
///
/// Returns candidates for all local non-loopback IPv4 addresses if bound to 0.0.0.0,
/// otherwise just the bound address.
pub fn gather_host_candidates(local_addr: SocketAddr) -> Vec<IceCandidate> {
    let mut candidates = Vec::new();
    let port = local_addr.port();

    if local_addr.ip().is_unspecified() {
        // Bound to 0.0.0.0 — enumerate local interfaces.
        // Use the "connect to 8.8.8.8" trick to find the default outbound IP.
        if let Ok(socket) = std::net::UdpSocket::bind("0.0.0.0:0")
            && socket.connect("8.8.8.8:80").is_ok()
            && let Ok(addr) = socket.local_addr()
        {
            let ip = addr.ip().to_string();
            candidates.push(IceCandidate {
                foundation: "1".into(),
                component: 1,
                transport: Transport::Udp,
                priority: compute_priority(CandidateType::Host, 1, 1),
                address: ip,
                port,
                candidate_type: CandidateType::Host,
                raddr: None,
                rport: None,
            });
        }
    } else {
        candidates.push(IceCandidate {
            foundation: "1".into(),
            component: 1,
            transport: Transport::Udp,
            priority: compute_priority(CandidateType::Host, 1, 1),
            address: local_addr.ip().to_string(),
            port,
            candidate_type: CandidateType::Host,
            raddr: None,
            rport: None,
        });
    }

    candidates
}

/// Gather a server-reflexive candidate by sending a STUN Binding Request to a public
/// STUN server. Returns None if the STUN server is unreachable.
pub async fn gather_srflx_candidate(socket: &UdpSocket, stun_server: &str) -> Option<IceCandidate> {
    // Resolve STUN server address
    let server_addr: SocketAddr = match tokio::net::lookup_host(stun_server).await {
        Ok(mut addrs) => addrs.next()?,
        Err(e) => {
            tracing::debug!("Failed to resolve STUN server {}: {}", stun_server, e);
            return None;
        }
    };

    let txn_id = generate_transaction_id();
    let request = build_stun_binding_request(&txn_id);

    // Send request and wait for response
    for attempt in 0..2 {
        if let Err(e) = socket.send_to(&request, server_addr).await {
            tracing::debug!("STUN send to {} failed: {}", server_addr, e);
            return None;
        }

        let mut buf = [0u8; 256];
        match tokio::time::timeout(Duration::from_secs(2), socket.recv_from(&mut buf)).await {
            Ok(Ok((len, _from))) => {
                let data = &buf[..len];
                if is_stun_response(data) {
                    // Verify transaction ID matches
                    if let Some(resp_txn) = get_transaction_id(data)
                        && resp_txn == txn_id
                        && let Some(mapped_addr) = parse_binding_response(data)
                    {
                        let local_addr = socket.local_addr().ok()?;
                        return Some(IceCandidate {
                            foundation: "2".into(),
                            component: 1,
                            transport: Transport::Udp,
                            priority: compute_priority(CandidateType::ServerReflexive, 1, 1),
                            address: mapped_addr.ip().to_string(),
                            port: mapped_addr.port(),
                            candidate_type: CandidateType::ServerReflexive,
                            raddr: Some(local_addr.ip().to_string()),
                            rport: Some(local_addr.port()),
                        });
                    }
                }
            }
            Ok(Err(e)) => {
                tracing::debug!("STUN recv error (attempt {}): {}", attempt, e);
            }
            Err(_) => {
                tracing::debug!("STUN timeout (attempt {})", attempt);
            }
        }
    }

    None
}

/// Compute ICE candidate priority per RFC 8445 section 5.1.2.1.
fn compute_priority(ctype: CandidateType, local_preference: u16, component: u8) -> u32 {
    let type_preference: u32 = match ctype {
        CandidateType::Host => 126,
        CandidateType::ServerReflexive => 100,
        CandidateType::Relay => 0,
    };
    (type_preference << 24) | ((local_preference as u32) << 8) | (256 - component as u32)
}

// ---------------------------------------------------------------------------
// ICE connectivity checks
// ---------------------------------------------------------------------------

/// The transaction IDs of our recent ICE checks: a Binding response only
/// counts when it answers one of them (and carries the peer's
/// MESSAGE-INTEGRITY), so a spoofed response can't name a path.
#[derive(Clone, Default)]
pub struct PendingChecks(Arc<std::sync::Mutex<std::collections::VecDeque<[u8; 12]>>>);

/// Most checks remembered (the initial checks send about 2 per candidate
/// a second for 15 s).
pub const MAX_PENDING_CHECKS: usize = 512;

impl PendingChecks {
    pub fn sent(&self, txn: [u8; 12]) {
        let mut q = self.0.lock().unwrap_or_else(|e| e.into_inner());
        q.push_back(txn);
        while q.len() > MAX_PENDING_CHECKS {
            q.pop_front();
        }
    }

    /// Whether `data` is a Binding success response to one of our checks,
    /// signed with the peer's password (taking that check off the list).
    pub fn answered(&self, data: &[u8], remote_pwd: &str) -> bool {
        if !is_stun_response(data) {
            return false;
        }
        let Some(txn) = get_transaction_id(data) else {
            return false;
        };
        let mut q = self.0.lock().unwrap_or_else(|e| e.into_inner());
        let Some(at) = q.iter().position(|t| *t == txn) else {
            return false;
        };
        if !verify_message_integrity(data, remote_pwd.as_bytes()) {
            return false;
        }
        q.remove(at);
        true
    }
}

/// Whether `data` is an ICE check we answer: a Binding request signed with
/// our password (MESSAGE-INTEGRITY, RFC 8445 7.3; one without it, or with
/// a wrong one, gets no answer and names no path).
pub fn is_signed_check(data: &[u8], local_pwd: &str) -> bool {
    is_stun_request(data) && verify_message_integrity(data, local_pwd.as_bytes())
}

/// Answer the peer's check in `data` (from `from`) if it is signed with
/// our password; whether it was.
pub async fn answer_check(
    socket: &UdpSocket,
    data: &[u8],
    from: SocketAddr,
    local_pwd: &str,
) -> bool {
    if !is_signed_check(data, local_pwd) {
        return false;
    }
    let Some(txn) = get_transaction_id(data) else {
        return false;
    };
    let response = build_binding_response(&txn, from, Some(local_pwd.as_bytes()));
    if let Err(e) = socket.send_to(&response, from).await {
        tracing::debug!("Failed to send STUN response to {}: {}", from, e);
    }
    true
}

/// Perform a single STUN connectivity check against a remote candidate.
///
/// Sends a STUN Binding Request with USERNAME, MESSAGE-INTEGRITY, and
/// FINGERPRINT. Returns the XOR-MAPPED-ADDRESS from the response (our
/// address as seen by the peer).
///
/// This is the socket's only reader while it runs: a response counts when
/// it answers one of this check's transaction IDs and is signed with the
/// peer's password, and the peer's own checks (signed with `local_pwd`)
/// are answered here, so no second reader takes the responses away.
#[allow(clippy::too_many_arguments)]
pub async fn check_candidate(
    socket: &UdpSocket,
    candidate_addr: SocketAddr,
    local_ufrag: &str,
    local_pwd: &str,
    remote_ufrag: &str,
    remote_pwd: &str,
    local_priority: u32,
    controlling: bool,
) -> Result<SocketAddr> {
    let username = format!("{}:{}", remote_ufrag, local_ufrag);
    let tie_breaker = {
        let id = uuid::Uuid::new_v4();
        let b = id.as_bytes();
        u64::from_be_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
    };
    let pending = PendingChecks::default();

    for attempt in 0..CHECK_MAX_RETRIES {
        let txn_id = generate_transaction_id();
        let request = build_ice_binding_request(
            &txn_id,
            &username,
            remote_pwd.as_bytes(),
            local_priority,
            controlling,
            tie_breaker,
        );
        pending.sent(txn_id);

        socket
            .send_to(&request, candidate_addr)
            .await
            .with_context(|| format!("STUN send to {} failed", candidate_addr))?;

        tracing::debug!(
            "ICE check #{} sent to {} (txn {:02x}{:02x}{:02x}{:02x}...)",
            attempt + 1,
            candidate_addr,
            txn_id[0],
            txn_id[1],
            txn_id[2],
            txn_id[3]
        );

        // One reader: our answers and the peer's checks both come here.
        let mut buf = [0u8; 1500];
        let deadline = tokio::time::Instant::now() + CHECK_TIMEOUT;

        loop {
            let remaining = deadline.saturating_duration_since(tokio::time::Instant::now());
            if remaining.is_zero() {
                break;
            }

            match tokio::time::timeout(remaining, socket.recv_from(&mut buf)).await {
                Ok(Ok((len, from))) => {
                    let data = &buf[..len];
                    if is_stun_request(data) {
                        if answer_check(socket, data, from, local_pwd).await {
                            tracing::debug!("Answered the peer's ICE check from {}", from);
                        }
                        continue;
                    }
                    // An answer to any of this candidate's attempts (a late
                    // one to an earlier attempt still proves the path).
                    if pending.answered(data, remote_pwd)
                        && let Some(mapped) = parse_binding_response(data)
                    {
                        tracing::debug!(
                            "ICE check success: {} -> mapped {}",
                            candidate_addr,
                            mapped
                        );
                        return Ok(mapped);
                    }
                }
                Ok(Err(e)) => {
                    tracing::debug!("recv error during ICE check: {}", e);
                    break;
                }
                Err(_) => {
                    // Timeout
                    break;
                }
            }
        }

        tracing::debug!("ICE check #{} to {} timed out", attempt + 1, candidate_addr);
    }

    bail!(
        "ICE connectivity check failed after {} attempts to {}",
        CHECK_MAX_RETRIES,
        candidate_addr
    )
}

// ---------------------------------------------------------------------------
// ICE Agent
// ---------------------------------------------------------------------------

/// Result of ICE connectivity checks.
#[derive(Debug, Clone)]
pub struct IceCheckResult {
    /// The verified remote address to send media to.
    pub remote_addr: SocketAddr,
    /// Our address as seen by the remote peer (from XOR-MAPPED-ADDRESS).
    pub mapped_addr: SocketAddr,
}

/// ICE agent that performs connectivity checks and handles incoming STUN requests.
pub struct IceAgent {
    /// Local ICE credentials.
    pub local_creds: IceCredentials,
    /// Remote ICE credentials.
    pub remote_creds: IceCredentials,
    /// Whether we are the controlling agent (answerer = controlled for incoming calls).
    pub controlling: bool,
}

impl IceAgent {
    /// Create a new ICE agent.
    pub fn new(
        local_creds: IceCredentials,
        remote_creds: IceCredentials,
        controlling: bool,
    ) -> Self {
        Self {
            local_creds,
            remote_creds,
            controlling,
        }
    }

    /// Run connectivity checks against remote candidates in priority order.
    ///
    /// Returns the first candidate that responds successfully. The peer's
    /// own checks are answered meanwhile by the same reader
    /// ([`check_candidate`]).
    pub async fn check_connectivity(
        &self,
        socket: Arc<UdpSocket>,
        remote_candidates: &[IceCandidate],
    ) -> Result<IceCheckResult> {
        // Sort candidates by priority (highest first), filter to UDP component 1
        let mut candidates: Vec<&IceCandidate> = remote_candidates
            .iter()
            .filter(|c| c.transport == Transport::Udp && c.component == 1)
            .collect();
        candidates.sort_by_key(|c| std::cmp::Reverse(c.priority));

        if candidates.is_empty() {
            bail!("No UDP candidates to check");
        }

        tracing::info!(
            "Starting ICE connectivity checks ({} candidates, local_ufrag={}, remote_ufrag={})",
            candidates.len(),
            self.local_creds.ufrag,
            self.remote_creds.ufrag
        );

        // Try each candidate
        let local_priority = compute_priority(CandidateType::Host, 1, 1);
        let mut last_error = None;

        for candidate in &candidates {
            let Some(candidate_addr) = candidate.socket_addr() else {
                tracing::debug!("Skipping unparseable candidate {}", candidate.address);
                continue;
            };

            match check_candidate(
                &socket,
                candidate_addr,
                &self.local_creds.ufrag,
                &self.local_creds.pwd,
                &self.remote_creds.ufrag,
                &self.remote_creds.pwd,
                local_priority,
                self.controlling,
            )
            .await
            {
                Ok(mapped) => {
                    return Ok(IceCheckResult {
                        remote_addr: candidate_addr,
                        mapped_addr: mapped,
                    });
                }
                Err(e) => {
                    tracing::debug!("ICE check to {} failed: {}", candidate_addr, e);
                    last_error = Some(e);
                }
            }
        }

        bail!(
            "All ICE connectivity checks failed. Last error: {}",
            last_error
                .map(|e| format!("{:#}", e))
                .unwrap_or_else(|| "unknown".into())
        )
    }

    /// Handle a single incoming STUN binding request and send a response.
    /// Returns the source address if it was a check signed with our
    /// password (an unsigned or wrongly signed one gets no answer).
    pub async fn handle_stun_request(
        &self,
        socket: &UdpSocket,
        data: &[u8],
        from: SocketAddr,
    ) -> Option<SocketAddr> {
        if !is_stun_request(data) {
            return None;
        }
        if !answer_check(socket, data, from, &self.local_creds.pwd).await {
            tracing::debug!("STUN request from {} failed MESSAGE-INTEGRITY check", from);
            return None;
        }
        tracing::debug!("Sent STUN binding response to {}", from);
        Some(from)
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
#[cfg_attr(ost_coverage, coverage(off))]
mod tests {
    #[test]
    fn checks_from_another_fork_are_not_the_peer() {
        let txn = generate_transaction_id();
        let pwd = uuid::Uuid::new_v4().to_string();
        let req = build_ice_binding_request(&txn, "ours:web1", pwd.as_bytes(), 1, false, 7);
        assert_eq!(username(&req).as_deref(), Some("ours:web1"));
        assert!(check_is_from(&req, "web1"));
        assert!(!check_is_from(&req, "desk"));
        assert!(check_is_from(&req, ""));
    }

    use super::*;

    #[test]
    fn test_parse_host_candidate() {
        let line = "a=candidate:1 1 UDP 2130706431 10.0.0.1 21730 typ host";
        let c = parse_candidate(line).unwrap();
        assert_eq!(c.foundation, "1");
        assert_eq!(c.component, 1);
        assert_eq!(c.transport, Transport::Udp);
        assert_eq!(c.priority, 2130706431);
        assert_eq!(c.address, "10.0.0.1");
        assert_eq!(c.port, 21730);
        assert_eq!(c.candidate_type, CandidateType::Host);
        assert!(c.raddr.is_none());
    }

    #[test]
    fn test_parse_relay_candidate() {
        let line =
            "a=candidate:3 1 UDP 184548351 52.114.0.1 27882 typ relay raddr 10.0.0.1 rport 11632";
        let c = parse_candidate(line).unwrap();
        assert_eq!(c.candidate_type, CandidateType::Relay);
        assert_eq!(c.raddr.as_deref(), Some("10.0.0.1"));
        assert_eq!(c.rport, Some(11632));
    }

    #[test]
    fn test_parse_srflx_candidate() {
        let line =
            "a=candidate:6 1 UDP 1694234111 203.0.113.1 11632 typ srflx raddr 10.0.0.1 rport 11632";
        let c = parse_candidate(line).unwrap();
        assert_eq!(c.candidate_type, CandidateType::ServerReflexive);
    }

    #[test]
    fn test_select_best_candidate() {
        let candidates = vec![
            IceCandidate {
                foundation: "3".into(),
                component: 1,
                transport: Transport::Udp,
                priority: 184548351,
                address: "52.114.0.1".into(),
                port: 27882,
                candidate_type: CandidateType::Relay,
                raddr: Some("10.0.0.1".into()),
                rport: Some(11632),
            },
            IceCandidate {
                foundation: "1".into(),
                component: 1,
                transport: Transport::Udp,
                priority: 2130706431,
                address: "10.0.0.1".into(),
                port: 21730,
                candidate_type: CandidateType::Host,
                raddr: None,
                rport: None,
            },
        ];

        let selected = select_remote_candidate(&candidates).unwrap();
        assert_eq!(selected.to_string(), "10.0.0.1:21730");
    }

    #[test]
    fn test_parse_candidates_from_sdp() {
        let sdp = "\
v=0\r\n\
o=- 0 0 IN IP4 10.0.0.1\r\n\
s=session\r\n\
t=0 0\r\n\
m=audio 21730 RTP/SAVP 0\r\n\
a=candidate:1 1 UDP 2130706431 10.0.0.1 21730 typ host\r\n\
a=candidate:1 2 UDP 2130705918 10.0.0.1 21731 typ host\r\n\
a=candidate:3 1 UDP 184548351 52.0.0.1 27882 typ relay raddr 10.0.0.1 rport 11632\r\n\
m=video 14606 RTP/SAVP 122\r\n\
a=candidate:1 1 UDP 2130706431 10.0.0.1 14606 typ host\r\n";

        let candidates = parse_candidates_from_sdp(sdp);
        assert_eq!(candidates.len(), 3);
    }

    #[test]
    fn test_stun_binding_request() {
        let txn_id = [1u8; 12];
        let req = build_stun_binding_request(&txn_id);
        assert_eq!(req.len(), 20);
        assert_eq!(&req[0..2], &[0x00, 0x01]);
        assert_eq!(&req[4..8], &[0x21, 0x12, 0xA4, 0x42]);
    }

    #[test]
    fn test_is_stun_response() {
        let mut resp = vec![0u8; 20];
        resp[0] = 0x01;
        resp[1] = 0x01;
        resp[4] = 0x21;
        resp[5] = 0x12;
        resp[6] = 0xA4;
        resp[7] = 0x42;
        assert!(is_stun_response(&resp));
        assert!(!is_stun_response(&[0u8; 20]));
        assert!(!is_stun_response(&[0u8; 5]));
    }

    #[test]
    fn test_crc32_known_values() {
        // "123456789" should produce CRC32 = 0xCBF43926
        assert_eq!(crc32(b"123456789"), 0xCBF43926);
        assert_eq!(crc32(b""), 0x00000000);
    }

    #[test]
    fn test_xor_mapped_address_roundtrip() {
        let addr: SocketAddr = "192.168.1.100:12345".parse().unwrap();
        let txn_id = [0x01u8; 12];
        let encoded = encode_xor_mapped_address(addr, &txn_id);
        let decoded = decode_xor_mapped_address(&encoded, &txn_id).unwrap();
        assert_eq!(decoded, addr);
    }

    #[test]
    fn test_build_binding_response_parseable() {
        let txn_id = [0xABu8; 12];
        let addr: SocketAddr = "10.0.0.1:5000".parse().unwrap();
        let response = build_binding_response(&txn_id, addr, None);

        assert!(is_stun_response(&response));
        let parsed = parse_binding_response(&response).unwrap();
        assert_eq!(parsed, addr);
    }

    #[test]
    fn test_ice_binding_request_has_integrity_and_fingerprint() {
        let txn_id = [0x42u8; 12];
        let key = b"testpassword";
        let request = build_ice_binding_request(&txn_id, "remote:local", key, 100, true, 0xDEAD);

        // Should be a valid STUN message
        assert!(is_stun_message(&request));
        assert!(is_stun_request(&request));

        // Should have MESSAGE-INTEGRITY that verifies
        assert!(verify_message_integrity(&request, key));

        // Wrong key should fail
        assert!(!verify_message_integrity(&request, b"wrongkey"));
    }

    #[test]
    fn test_ice_binding_request_fingerprint() {
        let txn_id = [0x42u8; 12];
        let key = b"testpassword";
        let request = build_ice_binding_request(&txn_id, "remote:local", key, 100, true, 0xDEAD);

        // Find FINGERPRINT attribute (last 8 bytes: 2 type + 2 length + 4 value)
        let len = request.len();
        assert!(len >= 28); // at least header + some attrs + fingerprint
        let fp_type = u16::from_be_bytes([request[len - 8], request[len - 7]]);
        assert_eq!(fp_type, ATTR_FINGERPRINT);

        let fp_val = u32::from_be_bytes([
            request[len - 4],
            request[len - 3],
            request[len - 2],
            request[len - 1],
        ]);

        // Verify: CRC32 of everything before FINGERPRINT, XOR'd with magic
        let crc = crc32(&request[..len - 8]);
        assert_eq!(fp_val, crc ^ FINGERPRINT_XOR);
    }

    #[test]
    fn test_candidate_to_sdp_line() {
        let c = IceCandidate {
            foundation: "1".into(),
            component: 1,
            transport: Transport::Udp,
            priority: 2130706431,
            address: "10.0.0.1".into(),
            port: 21730,
            candidate_type: CandidateType::Host,
            raddr: None,
            rport: None,
        };
        let line = c.to_sdp_line();
        assert_eq!(line, "candidate:1 1 UDP 2130706431 10.0.0.1 21730 typ host");
    }

    #[test]
    fn test_candidate_to_sdp_line_srflx() {
        let c = IceCandidate {
            foundation: "2".into(),
            component: 1,
            transport: Transport::Udp,
            priority: 1694498815,
            address: "203.0.113.1".into(),
            port: 11632,
            candidate_type: CandidateType::ServerReflexive,
            raddr: Some("10.0.0.1".into()),
            rport: Some(21730),
        };
        let line = c.to_sdp_line();
        assert!(line.contains("typ srflx"));
        assert!(line.contains("raddr 10.0.0.1 rport 21730"));
    }

    #[test]
    fn test_gather_host_candidates() {
        let addr: SocketAddr = "192.168.1.100:5000".parse().unwrap();
        let candidates = gather_host_candidates(addr);
        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].address, "192.168.1.100");
        assert_eq!(candidates[0].port, 5000);
        assert_eq!(candidates[0].candidate_type, CandidateType::Host);
    }

    #[test]
    fn test_compute_priority() {
        let host = compute_priority(CandidateType::Host, 65535, 1);
        let srflx = compute_priority(CandidateType::ServerReflexive, 65535, 1);
        let relay = compute_priority(CandidateType::Relay, 65535, 1);
        // Host should have highest priority
        assert!(host > srflx);
        assert!(srflx > relay);
    }

    fn random_pwd() -> String {
        uuid::Uuid::new_v4().simple().to_string()
    }

    #[test]
    fn only_signed_answers_to_our_checks_name_a_path() {
        let pending = PendingChecks::default();
        let pwd = &random_pwd();
        let guess = random_pwd();
        let addr: SocketAddr = "192.0.2.7:5000".parse().unwrap();
        let ours = generate_transaction_id();
        pending.sent(ours);

        // A spoofer doesn't know our transaction ID ...
        let other = generate_transaction_id();
        assert!(!pending.answered(
            &build_binding_response(&other, addr, Some(pwd.as_bytes())),
            pwd
        ));
        // ... nor the peer's password (or leaves MESSAGE-INTEGRITY out).
        assert!(!pending.answered(
            &build_binding_response(&ours, addr, Some(guess.as_bytes())),
            pwd
        ));
        assert!(!pending.answered(&build_binding_response(&ours, addr, None), pwd));
        // A request with our ID isn't an answer.
        let req = build_ice_binding_request(&ours, "a:b", pwd.as_bytes(), 1, true, 2);
        assert!(!pending.answered(&req, pwd));

        // The peer's answer counts, once.
        let real = build_binding_response(&ours, addr, Some(pwd.as_bytes()));
        assert!(pending.answered(&real, pwd));
        assert!(!pending.answered(&real, pwd));

        // Only the most recent checks are remembered.
        let first = generate_transaction_id();
        pending.sent(first);
        for _ in 0..MAX_PENDING_CHECKS {
            pending.sent(generate_transaction_id());
        }
        assert!(!pending.answered(
            &build_binding_response(&first, addr, Some(pwd.as_bytes())),
            pwd
        ));
    }

    #[test]
    fn only_checks_signed_with_our_password_are_answered() {
        let ours = random_pwd();
        let txn = generate_transaction_id();
        let signed = build_ice_binding_request(&txn, "us:peer", ours.as_bytes(), 1, true, 2);
        assert!(is_signed_check(&signed, &ours));
        // Right username, wrong password: a guess at our ufrag isn't enough.
        let forged =
            build_ice_binding_request(&txn, "us:peer", random_pwd().as_bytes(), 1, true, 2);
        assert!(check_is_from(&forged, "peer"));
        assert!(!is_signed_check(&forged, &ours));
        // No MESSAGE-INTEGRITY at all.
        assert!(!is_signed_check(&build_stun_binding_request(&txn), &ours));
        // A response isn't a check.
        let addr: SocketAddr = "192.0.2.7:5000".parse().unwrap();
        assert!(!is_signed_check(
            &build_binding_response(&txn, addr, Some(ours.as_bytes())),
            &ours
        ));
    }

    #[test]
    fn message_integrity_rejects_a_tag_off_by_one_bit_anywhere() {
        let key = random_pwd();
        let txn = generate_transaction_id();
        let req = build_ice_binding_request(&txn, "a:b", key.as_bytes(), 1, true, 2);
        assert!(verify_message_integrity(&req, key.as_bytes()));
        // MESSAGE-INTEGRITY's value: 20 bytes before FINGERPRINT (8 bytes).
        let mi = req.len() - 8 - 20;
        for i in 0..20 {
            let mut bad = req.clone();
            bad[mi + i] ^= 1;
            assert!(!verify_message_integrity(&bad, key.as_bytes()), "byte {i}");
        }
    }

    #[test]
    fn ipv6_candidates_have_an_address() {
        let c =
            parse_candidate("a=candidate:1 1 UDP 2130706431 2001:db8::7 3478 typ host").unwrap();
        assert_eq!(c.socket_addr(), Some("[2001:db8::7]:3478".parse().unwrap()));
        let v4 = parse_candidate("a=candidate:1 1 UDP 2130706431 10.0.0.1 21730 typ host").unwrap();
        assert_eq!(v4.socket_addr(), Some("10.0.0.1:21730".parse().unwrap()));
        // The legacy media sockets are IPv4: a higher-priority IPv6
        // candidate isn't picked over an IPv4 one, and alone isn't picked.
        assert_eq!(select_remote_candidate(std::slice::from_ref(&c)), None);
        let low_v4 = IceCandidate {
            priority: 1,
            ..v4.clone()
        };
        assert_eq!(
            select_remote_candidate(&[c.clone(), low_v4]),
            Some("10.0.0.1:21730".parse().unwrap())
        );
        let named = IceCandidate {
            address: "host.invalid".into(),
            ..c
        };
        assert_eq!(named.socket_addr(), None);
    }

    /// The agent reads its socket alone: the peer's check is answered and
    /// the peer's answer to ours completes the check, with no second
    /// reader taking either; a forged answer is ignored.
    #[tokio::test]
    async fn one_reader_answers_the_peer_and_takes_its_answer() {
        let ours = IceCredentials {
            ufrag: "us".into(),
            pwd: random_pwd(),
        };
        let theirs = IceCredentials {
            ufrag: "them".into(),
            pwd: random_pwd(),
        };
        let socket = Arc::new(UdpSocket::bind("127.0.0.1:0").await.unwrap());
        let our_addr = socket.local_addr().unwrap();
        let peer = UdpSocket::bind("127.0.0.1:0").await.unwrap();
        let peer_addr = peer.local_addr().unwrap();
        let candidate = parse_candidate(&format!(
            "a=candidate:1 1 UDP 2130706431 127.0.0.1 {} typ host",
            peer_addr.port()
        ))
        .unwrap();

        let (their_pwd, our_pwd) = (theirs.pwd.clone(), ours.pwd.clone());
        let peer_task = tokio::spawn(async move {
            let mut buf = [0u8; 1500];
            // Our first check arrives.
            let (n, from) = peer.recv_from(&mut buf).await.unwrap();
            assert!(is_signed_check(&buf[..n], &their_pwd));
            let txn = get_transaction_id(&buf[..n]).unwrap();
            // The peer checks us too, and sends a forged answer first.
            let check = build_ice_binding_request(
                &generate_transaction_id(),
                "us:them",
                our_pwd.as_bytes(),
                1,
                true,
                3,
            );
            peer.send_to(&check, from).await.unwrap();
            let wrong = random_pwd();
            let forged = build_binding_response(&txn, from, Some(wrong.as_bytes()));
            peer.send_to(&forged, from).await.unwrap();
            // Our answer to its check comes back signed with our password.
            let mut answered = false;
            while !answered {
                let (n, _) = peer.recv_from(&mut buf).await.unwrap();
                if is_stun_response(&buf[..n]) {
                    assert!(verify_message_integrity(&buf[..n], our_pwd.as_bytes()));
                    answered = true;
                }
            }
            // Then the real answer to our check.
            let real = build_binding_response(&txn, from, Some(their_pwd.as_bytes()));
            peer.send_to(&real, from).await.unwrap();
        });

        let agent = IceAgent::new(ours, theirs, false);
        let result = tokio::time::timeout(
            Duration::from_secs(5),
            agent.check_connectivity(socket, &[candidate]),
        )
        .await
        .expect("the check finished")
        .expect("the check succeeded");
        assert_eq!(result.remote_addr, peer_addr);
        assert_eq!(result.mapped_addr, our_addr);
        peer_task.await.unwrap();
    }
}

#[cfg(test)]
#[path = "ice_tests.rs"]
mod agent_tests;

#[cfg(test)]
#[path = "ice_attributes_tests.rs"]
mod attributes_tests;
