//! Engine `ping` deterministik: kabel point-to-point, ARP, IPv4 forwarding, ICMP echo.

use std::collections::{HashMap, VecDeque};
use std::net::Ipv4Addr;

/// (indeks node, indeks port)
pub type Port = (usize, usize);

pub struct Iface {
    pub ip: Ipv4Addr,
    pub prefix: u8,
    pub up: bool,
}

pub struct Rule {
    /// false = chain input, true = chain forward
    pub forward: bool,
    /// (alamat, prefix); prefix 0 = apa saja
    pub src: (Ipv4Addr, u8),
    pub dst: (Ipv4Addr, u8),
    pub drop: bool,
}

pub struct Node {
    /// Aturan pertama yang cocok menang; default accept.
    pub filters: Vec<Rule>,
    /// Indeks interface keluar yang di-masquerade.
    pub masq: Vec<usize>,
    pub router: bool,
    pub ifaces: Vec<Iface>,
    pub gateway: Option<Ipv4Addr>,
    /// Route statis: (tujuan, prefix, next hop)
    pub routes: Vec<(Ipv4Addr, u8, Ipv4Addr)>,
    pub switch: bool,
    /// VLAN tiap port switch: 0 = trunk, selain itu access.
    pub vlans: Vec<u16>,
    /// Port yang menjalankan server DHCP.
    pub dhcp: Vec<usize>,
    /// Interface VLAN router: (port fisik, vlan-id); menempati indeks terakhir `ifaces`.
    pub subs: Vec<(usize, u16)>,
    arp: HashMap<(usize, Ipv4Addr), Port>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Packet {
    ArpRequest { sender: Ipv4Addr, target: Ipv4Addr },
    ArpReply { sender: Ipv4Addr },
    /// step: 0 Discover, 1 Offer, 2 Request, 3 Ack
    Dhcp { step: u8, ip: Ipv4Addr, from: Ipv4Addr },
    Icmp { src: Ipv4Addr, dst: Ipv4Addr, ttl: u8, reply: bool },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hop {
    pub from: Port,
    pub to: Port,
    pub packet: Packet,
    pub src_mac: Port,
    /// None = broadcast
    pub dst_mac: Option<Port>,
    /// Tag 802.1Q, 0 = tanpa tag
    pub vlan: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PingError {
    NoRoute { node: usize },
    GatewayOutsideSubnet { node: usize },
    NoLink(Port),
    PortDown(Port),
    ArpTimeout { node: usize, ip: Ipv4Addr },
    NotForwarding { node: usize },
    TtlExpired { node: usize },
    BroadcastStorm,
    NoReply,
    NoDhcp,
    Filtered { node: usize },
}

pub struct Ping {
    /// Urutan frame di kabel, untuk mode step-by-step.
    pub trace: Vec<Hop>,
    pub result: Result<(), PingError>,
}

#[derive(Default)]
pub struct Net {
    pub nodes: Vec<Node>,
    links: Vec<(Port, Port)>,
}

#[derive(Default)]
struct Run {
    /// Conntrack NAT: (router, alamat publik, tujuan, sumber asli)
    nat: Vec<(usize, Ipv4Addr, Ipv4Addr, Ipv4Addr)>,
    queue: VecDeque<Hop>,
    /// Paket ICMP yang menunggu ARP: (port keluar, next hop, paket)
    pending: Vec<(Port, Ipv4Addr, Packet)>,
    /// Tabel MAC switch: (switch, vlan, mac) -> port
    macs: HashMap<(usize, u16, Port), usize>,
}

fn same_subnet(a: Ipv4Addr, b: Ipv4Addr, prefix: u8) -> bool {
    let mask = u32::MAX.checked_shl(32 - u32::from(prefix)).unwrap_or(0);
    u32::from(a) & mask == u32::from(b) & mask
}

impl Net {
    pub fn add(&mut self, router: bool, ifaces: Vec<Iface>, gateway: Option<Ipv4Addr>) -> usize {
        assert!(ifaces.iter().all(|i| i.prefix <= 32), "prefix maksimal 32");
        self.nodes.push(Node { filters: Vec::new(), masq: Vec::new(), router, ifaces, gateway, routes: Vec::new(), switch: false, vlans: Vec::new(), dhcp: Vec::new(), subs: Vec::new(), arp: HashMap::new() });
        self.nodes.len() - 1
    }

    /// Pasang kabel. Gagal jika port tidak ada atau sudah terpakai.
    pub fn connect(&mut self, a: Port, b: Port) -> bool {
        let free = |p: Port| {
            self.nodes.get(p.0).is_some_and(|n| p.1 < n.ifaces.len() - n.subs.len()) && self.peer(p).is_none()
        };
        let ok = a != b && free(a) && free(b);
        if ok {
            self.links.push((a, b));
        }
        ok
    }

    fn peer(&self, p: Port) -> Option<Port> {
        self.links.iter().find_map(|&(a, b)| {
            if a == p { Some(b) } else if b == p { Some(a) } else { None }
        })
    }

    pub fn ping(&mut self, from: usize, to: Ipv4Addr) -> Ping {
        let mut trace = Vec::new();
        let result = self.run(from, Some(to), &mut trace);
        Ping { trace, result }
    }

    /// DORA; sukses berarti port 0 milik `client` sudah mendapat alamat.
    pub fn dhcp(&mut self, client: usize) -> Ping {
        let mut trace = Vec::new();
        let result = self.run(client, None, &mut trace);
        Ping { trace, result: result.map_err(|e| if e == PingError::NoReply { PingError::NoDhcp } else { e }) }
    }

    fn free_ip(&self, server: Port) -> Option<Ipv4Addr> {
        let i = &self.nodes[server.0].ifaces[server.1];
        let base = u32::from(i.ip) & u32::MAX.checked_shl(32 - u32::from(i.prefix)).unwrap_or(0);
        // Semua host di subnet: tanpa alamat network, broadcast, dan yang sudah dipakai.
        let broadcast = base | u32::MAX.checked_shr(u32::from(i.prefix)).unwrap_or(0);
        (base.saturating_add(1)..broadcast)
            .map(Ipv4Addr::from)
            .find(|&ip| !self.nodes.iter().any(|n| n.ifaces.iter().any(|x| x.ip == ip)))
    }

    fn run(&mut self, origin: usize, target: Option<Ipv4Addr>, trace: &mut Vec<Hop>) -> Result<(), PingError> {
        if self.nodes[origin].ifaces.iter().any(|i| i.up && Some(i.ip) == target) {
            return Ok(());
        }
        let mut run = Run::default();
        match target {
            Some(t) => self.send(&mut run, origin, None, t, 64, false)?,
            None => self.transmit(&mut run, (origin, 0), None, Packet::Dhcp { step: 0, ip: Ipv4Addr::UNSPECIFIED, from: Ipv4Addr::UNSPECIFIED })?,
        }

        while let Some(hop) = run.queue.pop_front() {
            trace.push(hop);
            if trace.len() > 500 {
                return Err(PingError::BroadcastStorm);
            }
            let (node, phys) = hop.to;
            let n = &self.nodes[node];
            // Some(None): frame bertag yang tidak punya interface VLAN
            let sub = (hop.vlan != 0 && !n.switch).then(|| n.subs.iter().position(|&s| s == (phys, hop.vlan)));
            let port = match sub {
                Some(Some(k)) => n.ifaces.len() - n.subs.len() + k,
                _ => phys,
            };
            let iface = &n.ifaces[phys];
            if !iface.up {
                return Err(PingError::PortDown(hop.to));
            }
            let my_ip = self.nodes[node].ifaces[port].ip;
            let n = &self.nodes[node];
            if n.switch {
                let tag = |p: usize| n.vlans.get(p).copied().unwrap_or(1);
                let vlan = match tag(port) { 0 => hop.vlan.max(1), v => v };
                run.macs.insert((node, vlan, hop.src_mac), port);
                let out: Vec<usize> = match hop.dst_mac.and_then(|m| run.macs.get(&(node, vlan, m))) {
                    Some(&p) => vec![p],
                    None => (0..n.ifaces.len()).collect(),
                };
                for p in out {
                    if p != port && (tag(p) == 0 || tag(p) == vlan) {
                        if let Some(to) = self.peer((node, p)) {
                            run.queue.push_back(Hop { from: (node, p), to, vlan: if tag(p) == 0 { vlan } else { 0 }, ..hop });
                        }
                    }
                }
                continue;
            }
            if sub == Some(None) || hop.dst_mac.is_some_and(|m| m != hop.to) {
                continue;
            }
            match hop.packet {
                Packet::ArpRequest { sender, target } => {
                    if target == my_ip {
                        self.nodes[node].arp.insert((port, sender), hop.src_mac);
                        self.transmit(&mut run, (node, port), Some(hop.src_mac), Packet::ArpReply { sender: my_ip })?;
                    }
                }
                Packet::ArpReply { sender } => {
                    self.nodes[node].arp.insert((port, sender), hop.src_mac);
                    let (ready, waiting): (Vec<_>, Vec<_>) = run
                        .pending
                        .drain(..)
                        .partition(|&(p, next, _)| p == (node, port) && next == sender);
                    run.pending = waiting;
                    for (p, _, packet) in ready {
                        self.transmit(&mut run, p, Some(hop.src_mac), packet)?;
                    }
                }
                Packet::Dhcp { step, ip, from } => {
                    let server = self.nodes[node].dhcp.contains(&port);
                    let mine = node == origin && target.is_none();
                    let back = |ip, from, step| Packet::Dhcp { step, ip, from };
                    match step {
                        0 if server => {
                            let offer = self.free_ip((node, port)).ok_or(PingError::NoDhcp)?;
                            self.transmit(&mut run, (node, port), Some(hop.src_mac), back(offer, my_ip, 1))?;
                        }
                        1 if mine => self.transmit(&mut run, (node, port), None, back(ip, from, 2))?,
                        2 if server => self.transmit(&mut run, (node, port), Some(hop.src_mac), back(ip, my_ip, 3))?,
                        3 if mine => {
                            let server_iface = self.nodes[hop.src_mac.0].ifaces.iter().find(|i| i.ip == from);
                            let (gateway, prefix) = (from, server_iface.map_or(24, |i| i.prefix));
                            let me = &mut self.nodes[node];
                            me.ifaces[port].ip = ip;
                            me.ifaces[port].prefix = prefix;
                            me.gateway = Some(gateway);
                            return Ok(());
                        }
                        _ => {}
                    }
                }
                Packet::Icmp { src, mut dst, ttl, reply } => {
                    if reply {
                        if let Some(e) = run.nat.iter().find(|e| (e.0, e.1, e.2) == (node, dst, src)) {
                            dst = e.3;
                        }
                    }
                    let n = &self.nodes[node];
                    let local = n.ifaces.iter().any(|i| i.up && i.ip == dst);
                    let rule = n.filters.iter().find(|r| {
                        r.forward != local && same_subnet(r.src.0, src, r.src.1) && same_subnet(r.dst.0, dst, r.dst.1)
                    });
                    if rule.is_some_and(|r| r.drop) {
                        return Err(PingError::Filtered { node });
                    }
                    if local {
                        if !reply {
                            self.send(&mut run, node, Some(dst), src, 64, true)?;
                        } else if node == origin {
                            return Ok(());
                        }
                    } else if !self.nodes[node].router {
                        return Err(PingError::NotForwarding { node });
                    } else if ttl <= 1 {
                        return Err(PingError::TtlExpired { node });
                    } else {
                        self.send(&mut run, node, Some(src), dst, ttl - 1, reply)?;
                    }
                }
            }
        }
        // Antrean habis tanpa balasan: ada ARP yang tidak dijawab.
        let Some(&(port, ip, _)) = run.pending.first() else {
            return Err(PingError::NoReply);
        };
        Err(PingError::ArpTimeout { node: port.0, ip })
    }

    /// Cari route (connected dengan prefix terpanjang, lalu gateway) dan kirim ICMP.
    fn send(
        &self,
        run: &mut Run,
        node: usize,
        src: Option<Ipv4Addr>,
        dst: Ipv4Addr,
        ttl: u8,
        reply: bool,
    ) -> Result<(), PingError> {
        let n = &self.nodes[node];
        let connected = |ip: Ipv4Addr| {
            n.ifaces
                .iter()
                .enumerate()
                .filter(|(_, i)| i.up && same_subnet(i.ip, ip, i.prefix))
                .max_by_key(|(_, i)| i.prefix)
                .map(|(port, _)| port)
        };
        // shortcut: connected selalu menang atas route statis; RouterOS membandingkan prefix keduanya
        let via = n
            .routes
            .iter()
            .filter(|r| same_subnet(r.0, dst, r.1))
            .max_by_key(|r| r.1)
            .map(|r| r.2)
            .or(n.gateway);
        let (port, next) = match (connected(dst), via) {
            (Some(port), _) => (port, dst),
            (None, Some(gw)) => (connected(gw).ok_or(PingError::GatewayOutsideSubnet { node })?, gw),
            (None, None) => return Err(PingError::NoRoute { node }),
        };
        let mut src = src;
        if let Some(original) = src.filter(|_| !reply && n.masq.contains(&port)) {
            let public = n.ifaces[port].ip;
            run.nat.push((node, public, dst, original));
            src = Some(public);
        }
        let packet = Packet::Icmp { src: src.unwrap_or(n.ifaces[port].ip), dst, ttl, reply };
        if let Some(&mac) = n.arp.get(&(port, next)) {
            self.transmit(run, (node, port), Some(mac), packet)
        } else {
            run.pending.push(((node, port), next, packet));
            let request = Packet::ArpRequest { sender: n.ifaces[port].ip, target: next };
            self.transmit(run, (node, port), None, request)
        }
    }

    fn transmit(&self, run: &mut Run, from: Port, dst_mac: Option<Port>, packet: Packet) -> Result<(), PingError> {
        let n = &self.nodes[from.0];
        let (phys, vlan) = match from.1.checked_sub(n.ifaces.len() - n.subs.len()) {
            Some(k) => n.subs[k],
            None => (from.1, 0),
        };
        let from = (from.0, phys);
        let to = self.peer(from).ok_or(PingError::NoLink(from))?;
        run.queue.push_back(Hop { from, to, packet, src_mac: from, dst_mac, vlan });
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ip(s: &str) -> Ipv4Addr {
        s.parse().unwrap()
    }

    fn iface(s: &str) -> Iface {
        Iface { ip: ip(s), prefix: 24, up: true }
    }

    /// PC1 (0) — Router (1) — PC2 (2)
    fn lab() -> Net {
        let mut net = Net::default();
        net.add(false, vec![iface("192.168.1.10")], Some(ip("192.168.1.1")));
        net.add(true, vec![iface("192.168.1.1"), iface("192.168.2.1")], None);
        net.add(false, vec![iface("192.168.2.10")], Some(ip("192.168.2.1")));
        assert!(net.connect((0, 0), (1, 0)));
        assert!(net.connect((1, 1), (2, 0)));
        net
    }

    #[test]
    fn ping_lintas_subnet() {
        let mut net = lab();
        let first = net.ping(0, ip("192.168.2.10"));
        assert_eq!(first.result, Ok(()));
        // ARP di dua segmen (4 frame) + ICMP request dan reply (4 frame)
        assert_eq!(first.trace.len(), 8);
        // ping kedua memakai ARP cache
        assert_eq!(net.ping(0, ip("192.168.2.10")).trace.len(), 4);
    }

    #[test]
    fn konfigurasi_salah_memberi_alasan() {
        let dst = ip("192.168.2.10");

        let mut net = lab();
        net.nodes[0].gateway = Some(ip("10.0.0.1"));
        assert_eq!(net.ping(0, dst).result, Err(PingError::GatewayOutsideSubnet { node: 0 }));

        net.nodes[0].gateway = None;
        assert_eq!(net.ping(0, dst).result, Err(PingError::NoRoute { node: 0 }));

        net.nodes[0].gateway = Some(ip("192.168.1.99"));
        assert_eq!(
            net.ping(0, dst).result,
            Err(PingError::ArpTimeout { node: 0, ip: ip("192.168.1.99") })
        );

        let mut net = lab();
        net.nodes[2].ifaces[0].up = false;
        assert_eq!(net.ping(0, dst).result, Err(PingError::PortDown((2, 0))));

        let mut net = lab();
        net.nodes[2].gateway = None;
        assert_eq!(net.ping(0, dst).result, Err(PingError::NoRoute { node: 2 }));
    }

    #[test]
    fn route_statis_dua_router() {
        let mut net = Net::default();
        net.add(false, vec![iface("10.0.1.10")], Some(ip("10.0.1.1")));
        net.add(true, vec![iface("10.0.1.1"), iface("10.0.0.1")], None);
        net.add(true, vec![iface("10.0.0.2"), iface("10.0.2.1")], None);
        assert!(net.connect((0, 0), (1, 0)));
        assert!(net.connect((1, 1), (2, 0)));
        net.nodes[2].routes.push((ip("10.0.1.0"), 24, ip("10.0.0.1")));
        assert_eq!(net.ping(0, ip("10.0.0.2")).result, Ok(()));
        net.nodes[2].routes.clear();
        assert_eq!(net.ping(0, ip("10.0.0.2")).result, Err(PingError::NoRoute { node: 2 }));
    }

    #[test]
    fn switch_vlan_dan_dhcp() {
        let mut net = Net::default();
        net.add(false, vec![iface("0.0.0.0")], None);
        net.add(false, vec![iface("0.0.0.0"), iface("0.0.0.0"), iface("0.0.0.0")], None);
        net.add(true, vec![iface("192.168.5.1")], None);
        net.nodes[1].switch = true;
        net.nodes[1].vlans = vec![10, 10, 1];
        net.nodes[2].dhcp = vec![0];
        assert!(net.connect((0, 0), (1, 0)));
        assert!(net.connect((2, 0), (1, 1)));
        assert_eq!(net.dhcp(0).result, Ok(()));
        assert_eq!(net.nodes[0].ifaces[0].ip, ip("192.168.5.2"));
        assert_eq!(net.ping(0, ip("192.168.5.1")).result, Ok(()));
        net.nodes[1].vlans[1] = 20;
        net.nodes[0].arp.clear();
        assert!(net.ping(0, ip("192.168.5.1")).result.is_err());
        assert_eq!(net.dhcp(0).result, Err(PingError::NoDhcp));
    }

    #[test]
    fn router_on_a_stick() {
        let mut net = Net::default();
        net.add(false, vec![iface("0.0.0.0")], None);
        net.add(false, vec![iface("192.168.20.5")], Some(ip("192.168.20.1")));
        net.add(true, vec![iface("0.0.0.0"), iface("192.168.10.1"), iface("192.168.20.1")], None);
        net.add(false, vec![iface("0.0.0.0"), iface("0.0.0.0"), iface("0.0.0.0")], None);
        net.nodes[2].subs = vec![(0, 10), (0, 20)];
        net.nodes[2].dhcp = vec![1];
        net.nodes[3].switch = true;
        net.nodes[3].vlans = vec![10, 20, 0];
        assert!(net.connect((0, 0), (3, 0)));
        assert!(net.connect((1, 0), (3, 1)));
        assert!(net.connect((2, 0), (3, 2)));
        assert_eq!(net.dhcp(0).result, Ok(()));
        assert_eq!(net.nodes[0].ifaces[0].ip, ip("192.168.10.2"));
        assert_eq!(net.ping(0, ip("192.168.20.5")).result, Ok(()));
    }

    #[test]
    fn nat_dan_firewall() {
        let mut net = Net::default();
        net.add(false, vec![iface("192.168.1.10")], Some(ip("192.168.1.1")));
        net.add(true, vec![iface("192.168.1.1"), iface("10.0.0.1")], None);
        net.add(true, vec![iface("10.0.0.2")], None);
        assert!(net.connect((0, 0), (1, 0)));
        assert!(net.connect((1, 1), (2, 0)));
        let dst = ip("10.0.0.2");
        assert_eq!(net.ping(0, dst).result, Err(PingError::NoRoute { node: 2 }));
        net.nodes[1].masq = vec![1];
        assert_eq!(net.ping(0, dst).result, Ok(()));
        net.nodes[1].filters.push(Rule { forward: true, src: (ip("192.168.1.0"), 24), dst: (ip("0.0.0.0"), 0), drop: true });
        assert_eq!(net.ping(0, dst).result, Err(PingError::Filtered { node: 1 }));
    }

    #[test]
    fn kabel_dan_loop() {
        let mut net = Net::default();
        net.add(true, vec![iface("10.0.0.1")], Some(ip("10.0.0.2")));
        net.add(true, vec![iface("10.0.0.2")], Some(ip("10.0.0.1")));
        assert_eq!(net.ping(0, ip("8.8.8.8")).result, Err(PingError::NoLink((0, 0))));
        assert!(net.connect((0, 0), (1, 0)));
        assert!(!net.connect((0, 0), (1, 0)), "port sudah terpakai");
        assert!(matches!(net.ping(0, ip("8.8.8.8")).result, Err(PingError::TtlExpired { .. })));
    }
}
