use core::fmt;

use bytemuck::{Pod, Zeroable};

#[allow(non_camel_case_types)]
#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Pod, Zeroable)]
pub struct be_u16(u16);

impl From<u16> for be_u16 {
    fn from(value: u16) -> Self {
        be_u16(value.to_be())
    }
}

impl From<be_u16> for u16 {
    fn from(value: be_u16) -> Self {
        value.0.to_be()
    }
}

impl fmt::Debug for be_u16 {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:X}", u16::from_be(self.0))
    }
}