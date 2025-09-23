use bytemuck::checked::{from_bytes, from_bytes_mut};
use core::fmt;

use crate::iface::{IfaceId, IfaceTable};
use crate::mac::{MacAddr, MacAddrType};
use crate::mac_table::{MacLocation, MacTable};
use crate::utility::be_u16;

pub struct EtherFrame<T: AsRef<[u8]>> {
    buffer: T,
}

impl<T: AsRef<[u8]>> EtherFrame<T> {
    pub fn new(buffer: T) -> Self {
        Self { buffer }
    }

    pub fn dst_mac(&self) -> &MacAddr {
        from_bytes(&self.buffer.as_ref()[0..6])
    }

    pub fn src_mac(&self) -> &MacAddr {
        from_bytes(&self.buffer.as_ref()[6..12])
    }

    pub fn ethertype_length(&self) -> &be_u16 {
        from_bytes(&self.buffer.as_ref()[12..14])
    }

    pub fn payload(&self) -> &[u8] {
        &self.buffer.as_ref()[14..]
    }
}

#[allow(dead_code)]
impl<T: AsRef<[u8]> + AsMut<[u8]>> EtherFrame<T> {
    pub fn dst_mac_mut(&mut self) -> &mut MacAddr {
        from_bytes_mut(&mut self.buffer.as_mut()[0..6])
    }

    pub fn src_mac_mut(&mut self) -> &mut MacAddr {
        from_bytes_mut(&mut self.buffer.as_mut()[6..12])
    }

    pub fn ethertype_length_mut(&mut self) -> &mut be_u16 {
        from_bytes_mut(&mut self.buffer.as_mut()[12..14])
    }

    pub fn payload_mut(&mut self) -> &mut [u8] {
        &mut self.buffer.as_mut()[14..]
    }
}

impl<T: AsRef<[u8]>> fmt::Debug for EtherFrame<T> {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(
            f,
            "EthernetFrame {{ dst_mac: {:?}, src_mac: {:?}, ethertype_length: {:?}, payload_len: {} }}",
            self.dst_mac(),
            self.src_mac(),
            match EtherType::try_from(*self.ethertype_length()) {
                Ok(ether_type) => format!("{:?}", ether_type),
                Err(_) => format!("{:?}", self.ethertype_length()),
            },
            self.payload().len()
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EtherType {
    Ipv4 = 0x0800,
    Ipv6 = 0x86DD,
    Arp = 0x0806,
    Vlan = 0x8100,
}

impl TryFrom<be_u16> for EtherType {
    type Error = ();

    fn try_from(value: be_u16) -> Result<Self, Self::Error> {
        match value.into() {
            0x0800 => Ok(EtherType::Ipv4),
            0x86DD => Ok(EtherType::Ipv6),
            0x0806 => Ok(EtherType::Arp),
            0x8100 => Ok(EtherType::Vlan),
            _ => Err(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ether_frame_parsing() {
        // Test frame: dst_mac(6) + src_mac(6) + ethertype(2) + payload
        let frame_data = [
            // dst_mac: aa:bb:cc:dd:ee:ff
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, // src_mac: 11:22:33:44:55:66
            0x11, 0x22, 0x33, 0x44, 0x55, 0x66, // ethertype: IPv4 (0x0800)
            0x08, 0x00, // payload
            0x01, 0x02, 0x03, 0x04,
        ];

        let frame = EtherFrame::new(&frame_data);

        assert_eq!(
            frame.dst_mac().as_bytes(),
            &[0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff]
        );
        assert_eq!(
            frame.src_mac().as_bytes(),
            &[0x11, 0x22, 0x33, 0x44, 0x55, 0x66]
        );
        assert_eq!(frame.ethertype_length(), &be_u16::from(0x0800));
        assert_eq!(frame.payload(), &[0x01, 0x02, 0x03, 0x04]);
    }

    #[test]
    fn test_ether_frame_mutable() {
        let mut frame_data = [
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x08, 0x00,
            0x01, 0x02, 0x03, 0x04,
        ];

        let mut frame = EtherFrame::new(&mut frame_data);

        // Modify dst_mac
        *frame.dst_mac_mut() = MacAddr::from([0x99, 0x88, 0x77, 0x66, 0x55, 0x44]);
        assert_eq!(
            frame.dst_mac().as_bytes(),
            &[0x99, 0x88, 0x77, 0x66, 0x55, 0x44]
        );

        // Modify ethertype
        *frame.ethertype_length_mut() = be_u16::from(0x86DD);
        assert_eq!(*frame.ethertype_length(), be_u16::from(0x86DD));
    }

    #[test]
    fn test_ether_type_conversion() {
        assert_eq!(
            EtherType::try_from(be_u16::from(0x0800)),
            Ok(EtherType::Ipv4)
        );
        assert_eq!(
            EtherType::try_from(be_u16::from(0x86DD)),
            Ok(EtherType::Ipv6)
        );
        assert_eq!(
            EtherType::try_from(be_u16::from(0x0806)),
            Ok(EtherType::Arp)
        );
        assert_eq!(
            EtherType::try_from(be_u16::from(0x8100)),
            Ok(EtherType::Vlan)
        );
        assert_eq!(EtherType::try_from(be_u16::from(0x1234)), Err(()));
    }

    #[test]
    fn test_ether_type_values() {
        assert_eq!(EtherType::Ipv4 as u16, 0x0800);
        assert_eq!(EtherType::Ipv6 as u16, 0x86DD);
        assert_eq!(EtherType::Arp as u16, 0x0806);
        assert_eq!(EtherType::Vlan as u16, 0x8100);
    }

    #[test]
    fn test_ether_frame_debug() {
        let frame_data = [
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x08, 0x00,
            0x01, 0x02,
        ];

        let frame = EtherFrame::new(&frame_data);
        let debug_str = format!("{:?}", frame);

        assert!(debug_str.contains("EthernetFrame"));
        assert!(debug_str.contains("dst_mac"));
        assert!(debug_str.contains("src_mac"));
        assert!(debug_str.contains("payload_len: 2"));
    }

    #[test]
    fn test_ether_frame_with_unknown_ethertype() {
        let frame_data = [
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x12,
            0x34, // Unknown ethertype
            0x01, 0x02,
        ];

        let frame = EtherFrame::new(&frame_data);
        let debug_str = format!("{:?}", frame);

        // Should display the raw ethertype value when unknown
        assert!(debug_str.contains("1234") || debug_str.contains("0x1234"));
    }

    #[test]
    fn test_ether_frame_empty_payload() {
        let frame_data = [
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x08, 0x00,
        ];

        let frame = EtherFrame::new(&frame_data);
        assert_eq!(frame.payload().len(), 0);
    }

    #[test]
    fn test_ether_type_equality() {
        assert_eq!(EtherType::Ipv4, EtherType::Ipv4);
        assert_ne!(EtherType::Ipv4, EtherType::Ipv6);
        assert_ne!(EtherType::Arp, EtherType::Vlan);
    }
}

pub async fn pipeline(
    ether_frame: EtherFrame<&[u8]>,
    iface_id: IfaceId,
    mac_table: &MacTable,
    ifaces: &mut IfaceTable,
) {
    // Ethernet frame processing logic here
    match MacAddrType::classify(&ether_frame.src_mac()) {
        MacAddrType::Unicast => {
            mac_table.learn_mac(ether_frame.src_mac().clone(), iface_id);
        }
        _ => {
            dbg!("src_mac_addr not unicast, destruction", &ether_frame);
            return;
        }
    }

    match MacAddrType::classify(&ether_frame.dst_mac()) {
        MacAddrType::Unicast => {
            process_dst_unicast(ether_frame, iface_id, mac_table, ifaces).await;
        }
        MacAddrType::Broadcast => {
            process_dst_broadcast(ether_frame, iface_id, ifaces).await;
        }
        MacAddrType::Multicast => {
            dbg!("TODO: Multicast frame does not support now", &ether_frame);
        }
    }
}

async fn process_dst_unicast(
    ether_frame: EtherFrame<&[u8]>,
    iface_id: IfaceId,
    mac_table: &MacTable,
    ifaces: &mut IfaceTable,
) {
    // Unicast frame processing
    match mac_table.get_entry(ether_frame.dst_mac()) {
        Some(entry) => match entry.destination {
            MacLocation::Local => {
                // Frame destined for local interface, process accordingly
                process_dst_local(ether_frame).await;
            }
            MacLocation::Remote(out_iface_id) => {
                // Forward frame to the appropriate remote interface
                send_frame(ether_frame, out_iface_id, ifaces).await;
            }
        },
        None => {
            // MAC address not found in table, flooding
            flooding(ether_frame, iface_id, ifaces).await;
        }
    }
}

async fn send_frame(ether_frame: EtherFrame<&[u8]>, iface_id: IfaceId, ifaces: &mut IfaceTable) {
    ifaces
        .get_iface_by_id_mut(iface_id)
        .unwrap()
        .write(ether_frame.buffer.as_ref())
        .await
        .unwrap();
}

// フラッティング
pub async fn flooding(ether_frame: EtherFrame<&[u8]>, iface_id: IfaceId, ifaces: &mut IfaceTable) {
    for iface in ifaces {
        if iface.id != iface_id {
            // Here you would send the frame out via iface.raw_stream
            dbg!("Flooding frame out via interface {:?}", &iface.name);
            iface.write(ether_frame.buffer.as_ref()).await.unwrap();
        }
    }
}

async fn process_dst_local(ether_frame: EtherFrame<&[u8]>) {
    // Local frame processing logic here
    dbg!("TODO: Frame destined for local interface", &ether_frame);
}

async fn process_dst_broadcast(
    ether_frame: EtherFrame<&[u8]>,
    iface_id: IfaceId,
    ifaces: &mut IfaceTable,
) {
    // Broadcast frame processing logic here
    dbg!(
        "TODO: Broadcast frame processing not implemented",
        &ether_frame
    );
    flooding(ether_frame, iface_id, ifaces).await;
}
