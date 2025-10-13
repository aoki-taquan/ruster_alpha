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
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_unicast_detection() {
        let unicast_mac = MacAddr([0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6]);
        assert!(unicast_mac.is_unicast());
        assert!(!unicast_mac.is_multicast());
        assert!(!unicast_mac.is_broadcast());
    }

    #[test]
    fn test_multicast_detection() {
        let multicast_mac = MacAddr([0x01, 0x00, 0x5E, 0x00, 0x00, 0xFB]);
        assert!(!multicast_mac.is_unicast());
        assert!(multicast_mac.is_multicast());
        assert!(!multicast_mac.is_broadcast());
    }

    #[test]
    fn test_broadcast_detection() {
        let broadcast_mac = MacAddr([0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        assert!(!broadcast_mac.is_unicast());
        assert!(broadcast_mac.is_multicast());
        assert!(broadcast_mac.is_broadcast());
    }

    #[test]
    fn test_local_admin_bit() {
        let local_admin = MacAddr([0x02, 0x00, 0x00, 0x00, 0x00, 0x01]);
        let global = MacAddr([0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6]);

        assert!(local_admin.is_local_admin());
        assert!(!global.is_local_admin());
    }

    #[test]
    fn test_mac_addr_type_classification() {
        let broadcast = MacAddr([0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);
        let multicast = MacAddr([0x01, 0x00, 0x5E, 0x00, 0x00, 0xFB]);
        let unicast = MacAddr([0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6]);

        assert!(matches!(
            MacAddrType::classify(&broadcast),
            MacAddrType::Broadcast
        ));
        assert!(matches!(
            MacAddrType::classify(&multicast),
            MacAddrType::Multicast
        ));
        assert!(matches!(
            MacAddrType::classify(&unicast),
            MacAddrType::Unicast
        ));
    }

    #[test]
    fn test_from_bytes() {
        let bytes = [0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6];
        let mac = MacAddr::from(bytes);
        assert_eq!(mac.as_bytes(), &bytes);
    }

    #[test]
    fn test_display_format() {
        let mac = MacAddr([0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6]);
        assert_eq!(format!("{}", mac), "00:1B:63:84:45:E6");
        assert_eq!(format!("{:?}", mac), "00:1B:63:84:45:E6");
    }

    #[test]
    fn test_equality() {
        let mac1 = MacAddr([0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6]);
        let mac2 = MacAddr([0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6]);
        let mac3 = MacAddr([0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]);

        assert_eq!(mac1, mac2);
        assert_ne!(mac1, mac3);
    }

    #[test]
    fn test_clone_copy() {
        let mac = MacAddr([0x00, 0x1B, 0x63, 0x84, 0x45, 0xE6]);
        let cloned = mac.clone();
        let copied = mac;

        assert_eq!(mac, cloned);
        assert_eq!(mac, copied);
    }
}
