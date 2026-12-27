use serde::{Deserialize, Serialize};
use sim_core::{Iface, Net, Packet, PingError, Port, Rule};
use std::net::Ipv4Addr;

#[derive(Deserialize)]
struct IfaceIn {
    ip: String,
    prefix: u8,
}

#[derive(Deserialize)]
struct NodeIn {
    name: String,
    router: bool,
    gateway: String,
    ifaces: Vec<IfaceIn>,
    #[serde(default)]
    switch: bool,
    #[serde(default)]
    vlans: Vec<u16>,
    #[serde(default)]
    dhcp: Vec<usize>,
    /// (port, vlan-id, ip, prefix)
    /// (chain forward, src, dst, drop); alamat kosong = apa saja
    #[serde(default)]
    filters: Vec<(bool, String, String, bool)>,
    #[serde(default)]
    masq: Vec<usize>,
    #[serde(default)]
    subs: Vec<(usize, u16, String, u8)>,
    #[serde(default)]
    routes: Vec<(String, u8, String)>,
}

#[derive(Serialize)]
struct HopOut {
    from: usize,
    to: usize,
    label: &'static str,
}

#[derive(Serialize)]
struct PingOut {
    ok: bool,
    message: String,
    hops: Vec<HopOut>,
    /// (ip, prefix, gateway) hasil DHCP
    lease: Option<(String, u8, String)>,
}

/// Kosong berarti belum diisi.
fn parse_ip(s: &str) -> Result<Option<Ipv4Addr>, String> {
    let s = s.trim();
    if s.is_empty() {
        return Ok(None);
    }
    s.parse().map(Some).map_err(|_| format!("Alamat IP tidak valid: {s}"))
}

fn parse_net(s: &str) -> Result<(Ipv4Addr, u8), String> {
    if s.is_empty() {
        return Ok((Ipv4Addr::UNSPECIFIED, 0));
    }
    let (ip, prefix) = s.split_once('/').unwrap_or((s, "32"));
    match (parse_ip(ip)?, prefix.parse::<u8>()) {
        (Some(ip), Ok(p)) if p <= 32 => Ok((ip, p)),
        _ => Err(format!("Alamat firewall tidak valid: {s}")),
    }
}

fn explain(error: PingError, nodes: &[NodeIn]) -> String {
    let name = |n: usize| nodes[n].name.as_str();
    let port = |(n, p): Port| format!("{} ether{}", name(n), p + 1);
    match error {
        PingError::Filtered { node } => format!("Paket di-drop firewall di {}.", name(node)),
        PingError::BroadcastStorm => "Broadcast storm: ada loop antar switch.".into(),
        PingError::NoReply => "Tidak ada balasan. Cek VLAN dan kabel.".into(),
        PingError::NoDhcp => "Tidak ada server DHCP yang menjawab.".into(),
        PingError::NoRoute { node } => format!("{} tidak punya route ke tujuan. Isi gateway.", name(node)),
        PingError::GatewayOutsideSubnet { node } => format!("Gateway {} tidak satu subnet dengan port mana pun.", name(node)),
        PingError::NoLink(p) => format!("{} belum tersambung kabel.", port(p)),
        PingError::PortDown(p) => format!("{} sedang down.", port(p)),
        PingError::ArpTimeout { node, ip } => format!("{} tidak mendapat jawaban ARP dari {ip}. Cek IP dan kabel.", name(node)),
        PingError::NotForwarding { node } => format!("Paket nyasar ke {}, yang bukan router.", name(node)),
        PingError::TtlExpired { node } => format!("TTL habis di {}. Kemungkinan routing loop.", name(node)),
    }
}

#[tauri::command]
fn ping(nodes: Vec<NodeIn>, links: Vec<(Port, Port)>, from: usize, to: String) -> Result<PingOut, String> {
    let target = if to == "dhcp" { None } else { Some(parse_ip(&to)?.ok_or("Isi IP tujuan.")?) };
    if from >= nodes.len() {
        return Err("Perangkat asal tidak ditemukan.".into());
    }
    let mut net = Net::default();
    for node in &nodes {
        let mut ifaces = Vec::new();
        for i in &node.ifaces {
            if i.prefix > 32 {
                return Err(format!("Prefix {} harus 0 sampai 32.", node.name));
            }
            let ip = parse_ip(&i.ip)?;
            ifaces.push(Iface {
                ip: ip.unwrap_or(Ipv4Addr::UNSPECIFIED),
                prefix: if ip.is_some() { i.prefix } else { 32 },
                up: true,
            });
        }
        for (port, vlan, ip, prefix) in &node.subs {
            if *port >= node.ifaces.len() || !(1..=4094).contains(vlan) || *prefix > 32 {
                return Err(format!("Interface VLAN {} tidak valid.", node.name));
            }
            let ip = parse_ip(ip)?;
            ifaces.push(Iface {
                ip: ip.unwrap_or(Ipv4Addr::UNSPECIFIED),
                prefix: if ip.is_some() { *prefix } else { 32 },
                up: true,
            });
        }
        let id = net.add(node.router, ifaces, parse_ip(&node.gateway)?);
        net.nodes[id].switch = node.switch;
        net.nodes[id].vlans = node.vlans.clone();
        net.nodes[id].dhcp = node.dhcp.clone();
        net.nodes[id].subs = node.subs.iter().map(|s| (s.0, s.1)).collect();
        net.nodes[id].masq = node.masq.clone();
        for (forward, src, dst, drop) in &node.filters {
            net.nodes[id].filters.push(Rule { forward: *forward, src: parse_net(src)?, dst: parse_net(dst)?, drop: *drop });
        }
        for (dst, prefix, via) in &node.routes {
            match (parse_ip(dst)?, parse_ip(via)?) {
                (Some(d), Some(v)) if *prefix <= 32 => net.nodes[id].routes.push((d, *prefix, v)),
                _ => return Err(format!("Route {} tidak valid.", node.name)),
            }
        }
    }
    for (a, b) in links {
        if !net.connect(a, b) {
            return Err("Ada kabel yang tidak valid.".into());
        }
    }

    let result = match target {
        Some(t) => net.ping(from, t),
        None => net.dhcp(from),
    };
    let hops = result
        .trace
        .iter()
        .map(|h| HopOut {
            from: h.from.0,
            to: h.to.0,
            label: match h.packet {
                Packet::ArpRequest { .. } => "ARP request",
                Packet::ArpReply { .. } => "ARP reply",
                Packet::Dhcp { step: 0, .. } => "DHCP discover",
                Packet::Dhcp { step: 1, .. } => "DHCP offer",
                Packet::Dhcp { step: 2, .. } => "DHCP request",
                Packet::Dhcp { .. } => "DHCP ack",
                Packet::Icmp { reply: false, .. } => "ICMP request",
                Packet::Icmp { reply: true, .. } => "ICMP reply",
            },
        })
        .collect();
    let (ok, message) = match result.result {
        Ok(()) => (true, match target {
            Some(t) => format!("Balasan diterima dari {t}."),
            None => "Alamat diterima dari server DHCP.".into(),
        }),
        Err(e) => (false, explain(e, &nodes)),
    };
    let lease = (ok && target.is_none()).then(|| {
        let i = &net.nodes[from].ifaces[0];
        (i.ip.to_string(), i.prefix, net.nodes[from].gateway.map(|g| g.to_string()).unwrap_or_default())
    });
    Ok(PingOut { ok, message, hops, lease })
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![ping])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
