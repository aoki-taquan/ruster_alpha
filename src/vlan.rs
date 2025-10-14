use bytemuck::{checked::from_bytes, from_bytes_mut};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Visitor};

use crate::{
    ether::{EtherFrame, EtherFrameOps, EtherFrameOpsMut},
    mac::MacAddr,
    utility::be_u16,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VlanId {
    id: u16,
}

impl VlanId {
    /// Get the VLAN ID value
    // TODO
    #[allow(dead_code)]
    pub fn value(&self) -> u16 {
        self.id
    }
}

impl TryFrom<u16> for VlanId {
    type Error = ();

    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value & 0xF000 == 0 {
            Ok(VlanId { id: value & 0x0FFF }) // VLAN ID is 12 bits
        } else {
            Err(())
        }
    }
}

impl std::hash::Hash for VlanId {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

// Visitor for deserializing VLAN ID from a number
struct VlanIdVisitor;

impl<'de> Visitor<'de> for VlanIdVisitor {
    type Value = VlanId;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a VLAN ID between 0 and 4095")
    }

    fn visit_u16<E>(self, value: u16) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        VlanId::try_from(value)
            .map_err(|_| E::custom(format!("VLAN ID must be between 0 and 4095, got {}", value)))
    }

    fn visit_u32<E>(self, value: u32) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        if value <= u16::MAX as u32 {
            self.visit_u16(value as u16)
        } else {
            Err(E::custom(format!(
                "VLAN ID must be between 0 and 4095, got {}",
                value
            )))
        }
    }

    fn visit_u64<E>(self, value: u64) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        if value <= u16::MAX as u64 {
            self.visit_u16(value as u16)
        } else {
            Err(E::custom(format!(
                "VLAN ID must be between 0 and 4095, got {}",
                value
            )))
        }
    }

    fn visit_i32<E>(self, value: i32) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        if value >= 0 && value <= u16::MAX as i32 {
            self.visit_u16(value as u16)
        } else {
            Err(E::custom(format!(
                "VLAN ID must be between 0 and 4095, got {}",
                value
            )))
        }
    }

    fn visit_i64<E>(self, value: i64) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        if value >= 0 && value <= u16::MAX as i64 {
            self.visit_u16(value as u16)
        } else {
            Err(E::custom(format!(
                "VLAN ID must be between 0 and 4095, got {}",
                value
            )))
        }
    }

    fn visit_string<E>(self, v: String) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        match v.parse::<u16>() {
            Ok(num) => self.visit_u16(num),
            Err(_) => Err(E::custom(format!(
                "VLAN ID must be a number between 0 and 4095, got {}",
                v
            ))),
        }
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: serde::de::Error,
    {
        match v.parse::<u16>() {
            Ok(num) => self.visit_u16(num),
            Err(_) => Err(E::custom(format!(
                "VLAN ID must be a number between 0 and 4095, got {}",
                v
            ))),
        }
    }
}

impl<'de> Deserialize<'de> for VlanId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(VlanIdVisitor)
    }
}

impl Serialize for VlanId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_u16(self.id)
    }
}

pub struct TagVlanFrame<T: AsRef<[u8]>> {
    buffer: T,
}

impl<T: AsRef<[u8]>> TagVlanFrame<T> {
    #[allow(dead_code)]
    pub fn new(buffer: T) -> Self {
        Self { buffer }
    }

    #[allow(dead_code)]
    pub fn buffer(&self) -> &T {
        &self.buffer
    }
}

impl<T: AsRef<[u8]>> EtherFrameOps for TagVlanFrame<T> {
    fn dst_mac(&self) -> &MacAddr {
        from_bytes(&self.buffer.as_ref()[0..6])
    }

    fn src_mac(&self) -> &MacAddr {
        from_bytes(&self.buffer.as_ref()[6..12])
    }

    fn ethertype_length(&self) -> &be_u16 {
        // Inner EtherType/Length is after the 4-byte VLAN header
        from_bytes(&self.buffer.as_ref()[16..18])
    }

    fn payload(&self) -> &[u8] {
        // VLAN tagged frame payload starts after 4-byte VLAN tag
        &self.buffer.as_ref()[18..]
    }
}

impl<T: AsRef<[u8]> + AsMut<[u8]>> EtherFrameOpsMut for TagVlanFrame<T> {
    fn dst_mac_mut(&mut self) -> &mut MacAddr {
        from_bytes_mut(&mut self.buffer.as_mut()[0..6])
    }
    fn src_mac_mut(&mut self) -> &mut MacAddr {
        from_bytes_mut(&mut self.buffer.as_mut()[6..12])
    }
    fn ethertype_length_mut(&mut self) -> &mut be_u16 {
        // For VLAN tagged frames, this returns the TPID (0x8100)
        from_bytes_mut(&mut self.buffer.as_mut()[12..14])
    }
    fn payload_mut(&mut self) -> &mut [u8] {
        // VLAN tagged frame payload starts after 4-byte VLAN tag
        &mut self.buffer.as_mut()[18..]
    }
}

#[allow(dead_code)]
pub trait TagVlanFrameOps: EtherFrameOps {
    /// Get the Tag Protocol Identifier (TPID)
    fn tpid(&self) -> be_u16;
    /// Get the Priority Code Point (PCP)
    fn pcp(&self) -> u8;
    /// Get the Canonical Format Indicator (CFI)
    fn cfi(&self) -> bool;
    /// Get the VLAN Identifier (VID)
    fn vid(&self) -> VlanId;
}

#[allow(dead_code)]
pub trait TagVlanFrameOpsMut: TagVlanFrameOps {
    /// Set the Tag Protocol Identifier (TPID)  
    fn tpid_mut(&mut self) -> &mut be_u16;
    /// Set the Priority Code Point (PCP)
    fn set_pcp(&mut self, pcp: u8);
    /// Set the Canonical Format Indicator (CFI)
    fn set_cfi(&mut self, cfi: bool);
    /// Set the VLAN Identifier (VID)
    fn set_vid(&mut self, vid: VlanId);
}

impl<T: AsRef<[u8]>> TagVlanFrameOps for TagVlanFrame<T> {
    fn tpid(&self) -> be_u16 {
        // TPID is at the same position as ethertype_length in base frame
        *self.ethertype_length()
    }

    fn pcp(&self) -> u8 {
        // PCP is the upper 3 bits of the first byte of TCI
        (self.buffer.as_ref()[14] >> 5) & 0x07
    }

    fn cfi(&self) -> bool {
        // CFI is the 4th bit of the first byte of TCI
        (self.buffer.as_ref()[14] & 0x10) != 0
    }

    fn vid(&self) -> VlanId {
        // VID is the lower 12 bits of TCI
        let tci = u16::from_be_bytes([
            self.buffer.as_ref()[14] & 0x0F, // Lower 4 bits of first byte
            self.buffer.as_ref()[15],        // Second byte
        ]);
        VlanId::try_from(tci).unwrap()
    }
}

impl<T: AsRef<[u8]> + AsMut<[u8]>> TagVlanFrameOpsMut for TagVlanFrame<T> {
    fn tpid_mut(&mut self) -> &mut be_u16 {
        // TPID is at the same position as ethertype_length in base frame
        self.ethertype_length_mut()
    }

    fn set_pcp(&mut self, pcp: u8) {
        let pcp = (pcp & 0x07) << 5; // Ensure only upper 3 bits are used
        self.buffer.as_mut()[14] = (self.buffer.as_ref()[14] & 0x1F) | pcp;
    }

    fn set_cfi(&mut self, cfi: bool) {
        if cfi {
            self.buffer.as_mut()[14] |= 0x10; // Set the CFI bit
        } else {
            self.buffer.as_mut()[14] &= 0xEF; // Clear the CFI bit
        }
    }

    fn set_vid(&mut self, vid: VlanId) {
        let vid = vid.id & 0x0FFF; // Ensure only lower 12 bits are used
        self.buffer.as_mut()[14] = (self.buffer.as_ref()[14] & 0xF0) | ((vid >> 8) as u8 & 0x0F);
        self.buffer.as_mut()[15] = (vid & 0xFF) as u8;
    }
}

impl TagVlanFrame<&[u8]> {
    /// Add a VLAN tag to an untagged Ethernet frame
    /// Returns a new Vec<u8> containing the tagged frame
    pub fn add_vlan_tag(
        untagged_frame: EtherFrame<&[u8]>,
        pcp: u8,
        cfi: bool,
        vid: VlanId,
    ) -> Vec<u8> {
        let untagged_frame = untagged_frame.buffer();
        // Untagged frame: dst_mac(6) + src_mac(6) + ethertype(2) + payload
        // Tagged frame: dst_mac(6) + src_mac(6) + TPID(2) + TCI(2) + ethertype(2) + payload

        let mut tagged_frame = Vec::with_capacity(untagged_frame.len() + 4);

        // Copy dst_mac and src_mac (first 12 bytes)
        tagged_frame.extend_from_slice(&untagged_frame[0..12]);

        // Add TPID (0x8100 for VLAN)
        tagged_frame.extend_from_slice(&[0x81, 0x00]);

        // Construct TCI (Tag Control Information)
        // TCI = PCP (3 bits) | CFI (1 bit) | VID (12 bits)
        let pcp_bits = (pcp & 0x07) << 5;
        let cfi_bit = if cfi { 0x10 } else { 0x00 };
        let vid_high = ((vid.id >> 8) & 0x0F) as u8;
        let vid_low = (vid.id & 0xFF) as u8;

        let tci_byte1 = pcp_bits | cfi_bit | vid_high;
        let tci_byte2 = vid_low;

        tagged_frame.push(tci_byte1);
        tagged_frame.push(tci_byte2);

        // Copy original ethertype and payload (from byte 12 onwards)
        tagged_frame.extend_from_slice(&untagged_frame[12..]);

        tagged_frame
    }

    /// Remove VLAN tag from a tagged Ethernet frame
    /// Returns a new Vec<u8> containing the untagged frame

    pub fn remove_vlan_tag(self) -> Vec<u8> {
        // Tagged frame: dst_mac(6) + src_mac(6) + TPID(2) + TCI(2) + ethertype(2) + payload
        // Untagged frame: dst_mac(6) + src_mac(6) + ethertype(2) + payload

        let mut untagged_frame = Vec::with_capacity(self.buffer.len() - 4);

        // Copy dst_mac and src_mac (first 12 bytes)
        untagged_frame.extend_from_slice(&self.buffer[0..12]);

        // Skip TPID(2) and TCI(2), copy ethertype and payload (from byte 16 onwards)
        untagged_frame.extend_from_slice(&self.buffer[16..]);

        untagged_frame
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json;

    #[test]
    fn test_vlan_id_deserialize() {
        // Test deserializing from JSON number
        let json = "100";
        let vlan_id: VlanId = serde_json::from_str(json).unwrap();
        assert_eq!(vlan_id.value(), 100);

        // Test with maximum valid VLAN ID
        let json = "4095";
        let vlan_id: VlanId = serde_json::from_str(json).unwrap();
        assert_eq!(vlan_id.value(), 4095);

        // Test with minimum valid VLAN ID
        let json = "0";
        let vlan_id: VlanId = serde_json::from_str(json).unwrap();
        assert_eq!(vlan_id.value(), 0);

        // Test invalid VLAN ID (too large)
        let json = "4096";
        let result: Result<VlanId, _> = serde_json::from_str(json);
        assert!(result.is_err());
    }

    #[test]
    fn test_vlan_id_try_from() {
        // Test valid VLAN IDs
        assert!(VlanId::try_from(100).is_ok());
        assert!(VlanId::try_from(4095).is_ok());
        assert!(VlanId::try_from(0).is_ok());

        // Test invalid VLAN ID (has bits in positions 12-15)
        assert!(VlanId::try_from(0xF000).is_err());
        assert!(VlanId::try_from(0x8000).is_err());
    }

    #[test]
    fn test_add_vlan_tag() {
        // Create an untagged Ethernet frame
        // dst_mac(6) + src_mac(6) + ethertype(2) + payload
        let untagged_frame = vec![
            // dst_mac: aa:bb:cc:dd:ee:ff
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, // src_mac: 11:22:33:44:55:66
            0x11, 0x22, 0x33, 0x44, 0x55, 0x66, // ethertype: IPv4 (0x0800)
            0x08, 0x00, // payload
            0x01, 0x02, 0x03, 0x04,
        ];

        let vlan_id = VlanId::try_from(100).unwrap();
        let tagged_frame =
            TagVlanFrame::add_vlan_tag(EtherFrame::new(&untagged_frame), 3, false, vlan_id);

        // Check frame length increased by 4 bytes (TPID + TCI)
        assert_eq!(tagged_frame.len(), untagged_frame.len() + 4);

        // Check dst_mac and src_mac remain unchanged
        assert_eq!(&tagged_frame[0..6], &untagged_frame[0..6]);
        assert_eq!(&tagged_frame[6..12], &untagged_frame[6..12]);

        // Check TPID is 0x8100
        assert_eq!(&tagged_frame[12..14], &[0x81, 0x00]);

        // Check TCI
        // PCP=3 (011), CFI=0 (0), VID=100 (0000 01100100)
        // First byte: 0110 0000 = 0x60
        // Second byte: 0110 0100 = 0x64
        assert_eq!(tagged_frame[14], 0x60);
        assert_eq!(tagged_frame[15], 0x64);

        // Check original ethertype and payload are preserved
        assert_eq!(&tagged_frame[16..18], &untagged_frame[12..14]);
        assert_eq!(&tagged_frame[18..], &untagged_frame[14..]);

        // Parse the tagged frame to verify
        let parsed_frame = TagVlanFrame::new(&tagged_frame[..]);
        assert_eq!(parsed_frame.pcp(), 3);
        assert_eq!(parsed_frame.cfi(), false);
        assert_eq!(parsed_frame.vid(), vlan_id);
    }

    #[test]
    fn test_remove_vlan_tag() {
        // Create a VLAN-tagged Ethernet frame
        // dst_mac(6) + src_mac(6) + TPID(2) + TCI(2) + ethertype(2) + payload
        let tagged_frame = vec![
            // dst_mac: aa:bb:cc:dd:ee:ff
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, // src_mac: 11:22:33:44:55:66
            0x11, 0x22, 0x33, 0x44, 0x55, 0x66, // TPID: 0x8100
            0x81, 0x00,
            // TCI: PCP=5, CFI=1, VID=200
            // PCP=5 (101), CFI=1 (1), VID=200 (0000 11001000)
            // First byte: 1011 0000 = 0xB0
            // Second byte: 1100 1000 = 0xC8
            0xB0, 0xC8, // ethertype: IPv4 (0x0800)
            0x08, 0x00, // payload
            0x01, 0x02, 0x03, 0x04,
        ];

        let untagged_frame = TagVlanFrame::remove_vlan_tag(TagVlanFrame::new(&tagged_frame[..]));

        // Check frame length decreased by 4 bytes
        assert_eq!(untagged_frame.len(), tagged_frame.len() - 4);

        // Check dst_mac and src_mac remain unchanged
        assert_eq!(&untagged_frame[0..6], &tagged_frame[0..6]);
        assert_eq!(&untagged_frame[6..12], &tagged_frame[6..12]);

        // Check ethertype is now at position 12-14
        assert_eq!(&untagged_frame[12..14], &[0x08, 0x00]);

        // Check payload is preserved
        assert_eq!(&untagged_frame[14..], &tagged_frame[18..]);
    }

    #[test]
    fn test_add_and_remove_vlan_tag_roundtrip() {
        // Original untagged frame
        let original_frame = vec![
            0xaa, 0xbb, 0xcc, 0xdd, 0xee, 0xff, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x08, 0x00,
            0x01, 0x02, 0x03, 0x04, 0x05, 0x06,
        ];

        let vlan_id = VlanId::try_from(42).unwrap();

        // Add VLAN tag
        let tagged_frame =
            TagVlanFrame::add_vlan_tag(EtherFrame::new(&original_frame), 7, true, vlan_id);

        // Remove VLAN tag
        let untagged_frame = TagVlanFrame::remove_vlan_tag(TagVlanFrame::new(&tagged_frame[..]));

        // Should match the original frame
        assert_eq!(untagged_frame, original_frame);
    }
}
