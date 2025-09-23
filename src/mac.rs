use bytemuck::{Pod, Zeroable};
use core::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Pod, Zeroable, Hash)]
#[repr(C)]
pub struct MacAddr([u8; 6]);

impl MacAddr {
    pub fn is_unicast(&self) -> bool {
        (self.0[0] & 0x01) == 0
    }

    pub fn is_multicast(&self) -> bool {
        (self.0[0] & 0x01) == 1
    }

    pub fn is_broadcast(&self) -> bool {
        self.0 == [0xFF; 6]
    }

    pub fn is_local_admin(&self) -> bool {
        (self.0[0] & 0x02) == 0x02
    }

    pub fn as_bytes(&self) -> &[u8; 6] {
        &self.0
    }
}

pub enum MacAddrType {
    Unicast,
    Multicast,
    Broadcast,
}

impl MacAddrType {
    pub fn classify(mac: &MacAddr) -> MacAddrType {
        match mac.0 {
            [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF] => MacAddrType::Broadcast,
            _ if (mac.0[0] & 0x01) == 1 => MacAddrType::Multicast,
            _ => MacAddrType::Unicast,
        }
    }
}

impl From<[u8; 6]> for MacAddr {
    fn from(bytes: [u8; 6]) -> Self {
        MacAddr(bytes)
    }
}

impl fmt::Debug for MacAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            self.0[0], self.0[1], self.0[2], self.0[3], self.0[4], self.0[5]
        )
    }
}

impl fmt::Display for MacAddr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            self.0[0], self.0[1], self.0[2], self.0[3], self.0[4], self.0[5]
        )
    }
}
