use afpacket::tokio::RawPacketStream;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
pub type IfaceId = u32; // Placeholder type for interface identifier

#[derive(Clone)]
pub struct Iface {
    pub id: IfaceId,
    pub name: String,
    pub mac: crate::mac::MacAddr,
    pub(crate) raw_stream: RawPacketStream,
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

    fn init_iface(name: &str, id: IfaceId) -> Option<Iface> {
        let mut raw_stream = RawPacketStream::new().unwrap();
        raw_stream.bind(name).unwrap();

        Some(Iface {
            id,
            name: name.to_string(),
            // TODO実装用修正
            mac: crate::mac::MacAddr::from([0, 0, 0, 0, 0, (id % 256) as u8]),
            raw_stream: raw_stream,
        })
    }

    pub fn init_ifaces(names: Vec<&str>) -> Self {
        let mut ifaces = Vec::new();
        for (id, name) in names.iter().enumerate() {
            if let Some(iface) = Self::init_iface(name, id as IfaceId) {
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
