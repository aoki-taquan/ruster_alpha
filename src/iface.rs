use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

use crate::af_packet::AsyncAfPacketSocket;
use crate::config::{CaptureMethod, InterfaceType, PhysicalInterface};

pub type IfaceId = u32; // Placeholder type for interface identifier

/// Enum to support different packet capture methods
#[derive(Clone)]
pub enum RawStream {
    AfPacket(AsyncAfPacketSocket),
    // 将来的な拡張
    // AfXdp(AsyncAfXdpSocket),
    // Pcap(AsyncPcapStream),
}

impl AsyncRead for RawStream {
    fn poll_read(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        match &mut *self {
            RawStream::AfPacket(stream) => std::pin::Pin::new(stream).poll_read(cx, buf),
        }
    }
}

impl AsyncWrite for RawStream {
    fn poll_write(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
        buf: &[u8],
    ) -> std::task::Poll<std::io::Result<usize>> {
        match &mut *self {
            RawStream::AfPacket(stream) => std::pin::Pin::new(stream).poll_write(cx, buf),
        }
    }

    fn poll_flush(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        match &mut *self {
            RawStream::AfPacket(stream) => std::pin::Pin::new(stream).poll_flush(cx),
        }
    }

    fn poll_shutdown(
        mut self: std::pin::Pin<&mut Self>,
        cx: &mut std::task::Context<'_>,
    ) -> std::task::Poll<std::io::Result<()>> {
        match &mut *self {
            RawStream::AfPacket(stream) => std::pin::Pin::new(stream).poll_shutdown(cx),
        }
    }
}

#[derive(Clone)]
pub struct Iface {
    pub id: IfaceId,
    pub name: String,
    pub mac: crate::mac::MacAddr,
    pub(crate) raw_stream: RawStream,
    pub native_vlan: crate::vlan::VlanId,
    pub allowed_vlans: Vec<crate::vlan::VlanId>,
    pub capture_method: CaptureMethod,
}

impl Iface {
    pub async fn write(&mut self, data: &[u8]) -> Result<usize, std::io::Error> {
        self.raw_stream.write(data).await
    }

    pub async fn read(&mut self, buf: &mut [u8]) -> Result<usize, std::io::Error> {
        self.raw_stream.read(buf).await
    }
}

#[derive(Clone)]
pub struct IfaceTable {
    ifaces: Vec<Iface>,
}

impl IfaceTable {
    pub fn new() -> Self {
        IfaceTable { ifaces: Vec::new() }
    }

    fn init_iface(id: IfaceId, name: &str, iface_cfg: &InterfaceType) -> Option<Iface> {
        match iface_cfg {
            InterfaceType::Physical(phys_cfg) => Self::init_iface_phys(id, name, phys_cfg),
            InterfaceType::Vlan(_vlan_cfg) => {
                // VLAN interfaces are not physical interfaces; skip initialization here
                todo!("VLAN interfaces are not supported yet")
            }
        }
    }

    pub fn init_iface_phys(id: IfaceId, name: &str, phys_cfg: &PhysicalInterface) -> Option<Iface> {
        match &phys_cfg.state {
            crate::config::SwitchportState::Switchport(switch_cfg) => {
                // Create socket based on capture method
                let raw_stream = match phys_cfg.capture_method {
                    CaptureMethod::AfPacket => {
                        match AsyncAfPacketSocket::new_with_interface(name) {
                            Ok(stream) => RawStream::AfPacket(stream),
                            Err(e) => {
                                eprintln!("Failed to create AF_PACKET socket for {}: {}", name, e);
                                return None;
                            }
                        }
                    } // 将来的な拡張
                      // CaptureMethod::AfXdp => {
                      //     match AfXdpStream::new_with_interface(name) {
                      //         Ok(stream) => RawStream::AfXdp(stream),
                      //         Err(e) => {
                      //             eprintln!("Failed to create AF_XDP socket for {}: {}", name, e);
                      //             return None;
                      //         }
                      //     }
                      // }
                };

                Some(Iface {
                    id,
                    name: name.to_string(),
                    mac: crate::mac::MacAddr::from([0, 0, 0, 0, 0, (id % 256) as u8]), // TODO 実際のMACアドレスを取得する
                    raw_stream,
                    native_vlan: switch_cfg.native_vlan,
                    allowed_vlans: switch_cfg.allowed_vlans.clone(),
                    capture_method: phys_cfg.capture_method.clone(),
                })
            }
            crate::config::SwitchportState::Routed(_route_cfg) => {
                todo!("Routed interfaces are not supported yet")
            }
        }
    }

    pub fn init_ifaces(config: &crate::config::Config) -> Self {
        let mut ifaces = Vec::new();
        for (id, (name, iface_cfg)) in config.interfaces.iter().enumerate() {
            if let Some(iface) = Self::init_iface(id as IfaceId, name, iface_cfg) {
                ifaces.push(iface);
            }
        }
        IfaceTable { ifaces }
    }

    pub fn get_iface_by_id(&self, id: IfaceId) -> Option<&Iface> {
        self.ifaces.get(id as usize)
    }

    pub fn get_iface_by_id_mut(&mut self, id: IfaceId) -> Option<&mut Iface> {
        self.ifaces.get_mut(id as usize)
    }
}

impl IntoIterator for IfaceTable {
    type Item = Iface;
    type IntoIter = std::vec::IntoIter<Iface>;

    fn into_iter(self) -> Self::IntoIter {
        self.ifaces.into_iter()
    }
}

impl<'a> IntoIterator for &'a IfaceTable {
    type Item = &'a Iface;
    type IntoIter = std::slice::Iter<'a, Iface>;

    fn into_iter(self) -> Self::IntoIter {
        self.ifaces.iter()
    }
}

impl<'a> IntoIterator for &'a mut IfaceTable {
    type Item = &'a mut Iface;
    type IntoIter = std::slice::IterMut<'a, Iface>;

    fn into_iter(self) -> Self::IntoIter {
        self.ifaces.iter_mut()
    }
}
