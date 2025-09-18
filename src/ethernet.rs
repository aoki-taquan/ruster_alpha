#![allow(dead_code)]
use bytemuck::checked::{from_bytes, from_bytes_mut};
use core::fmt;

use crate::mac::MacAddress;
use crate::utility::be_u16;

pub struct EthernetFrame<T: AsRef<[u8]>> {
    buffer: T,
}

impl<T: AsRef<[u8]>> EthernetFrame<T> {
    pub fn new(buffer: T) -> Self {
        Self { buffer }
    }

    pub fn dst_mac(&self) -> &MacAddress {
        from_bytes(&self.buffer.as_ref()[0..6])
    }

    pub fn src_mac(&self) -> &MacAddress {
        from_bytes(&self.buffer.as_ref()[6..12])
    }

    pub fn ethertype_length(&self) -> &be_u16 {
        from_bytes(&self.buffer.as_ref()[12..14])
    }

    pub fn payload(&self) -> &[u8] {
        &self.buffer.as_ref()[14..]
    }
}

impl<T: AsRef<[u8]> + AsMut<[u8]>> EthernetFrame<T> {
    pub fn dst_mac_mut(&mut self) -> &mut MacAddress {
        from_bytes_mut(&mut self.buffer.as_mut()[0..6])
    }

    pub fn src_mac_mut(&mut self) -> &mut MacAddress {
        from_bytes_mut(&mut self.buffer.as_mut()[6..12])
    }

    pub fn ethertype_length_mut(&mut self) -> &mut be_u16 {
        from_bytes_mut(&mut self.buffer.as_mut()[12..14])
    }

    pub fn payload_mut(&mut self) -> &mut [u8] {
        &mut self.buffer.as_mut()[14..]
    }
}

impl<T: AsRef<[u8]>> fmt::Debug for EthernetFrame<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "EthernetFrame {{ dst_mac: {:?}, src_mac: {:?}, ethertype_length: {:?}, payload_len: {} }}",
            self.dst_mac(),
            self.src_mac(),
            match EthernetType::try_from(*self.ethertype_length()) {
                Ok(ether_type) => format!("{:?}", ether_type),
                Err(_) => format!("{:?}", self.ethertype_length()),
            },
            self.payload().len()
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EthernetType {
    Ipv4 = 0x0800,
    Ipv6 = 0x86DD,
    Arp = 0x0806,
    Vlan = 0x8100,
}

impl TryFrom<be_u16> for EthernetType {
    type Error = ();

    fn try_from(value: be_u16) -> Result<Self, Self::Error> {
        match value.into() {
            0x0800 => Ok(EthernetType::Ipv4),
            0x86DD => Ok(EthernetType::Ipv6),
            0x0806 => Ok(EthernetType::Arp),
            0x8100 => Ok(EthernetType::Vlan),
            _ => Err(()),
        }
    }
}
