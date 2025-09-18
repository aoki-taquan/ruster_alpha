#![allow(dead_code)]

use bytemuck::{Pod, Zeroable};
use core::fmt;

#[derive(Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
#[repr(C)]
pub struct MacAddress([u8; 6]);

pub enum MacAddressType {
    Unicast,
    Multicast,
    Broadcast,
}
pub fn classify_mac_address(mac: &MacAddress) -> MacAddressType {
    match mac.0 {
        [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF] => MacAddressType::Broadcast,
        _ if (mac.0[0] & 0x01) == 1 => MacAddressType::Multicast,
        _ => MacAddressType::Unicast,
    }
}

pub fn is_unicast(mac: &MacAddress) -> bool {
    (mac.0[0] & 0x01) == 0
}

pub fn is_multicast(mac: &MacAddress) -> bool {
    (mac.0[0] & 0x01) == 1
}

pub fn is_broadcast(mac: &MacAddress) -> bool {
    mac.0 == [0xFF; 6]
}

pub fn is_local_admin(mac: &MacAddress) -> bool {
    (mac.0[0] & 0x02) == 0x02
}

pub fn as_bytes(mac: &MacAddress) -> &[u8; 6] {
    &mac.0
}

impl From<[u8; 6]> for MacAddress {
    fn from(bytes: [u8; 6]) -> Self {
        MacAddress(bytes)
    }
}

impl fmt::Debug for MacAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            self.0[0], self.0[1], self.0[2], self.0[3], self.0[4], self.0[5]
        )
    }
}

impl fmt::Display for MacAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{:02X}:{:02X}:{:02X}:{:02X}:{:02X}:{:02X}",
            self.0[0], self.0[1], self.0[2], self.0[3], self.0[4], self.0[5]
        )
    }
}
