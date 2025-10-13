use core::fmt;
use std::ops::BitAnd;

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

impl BitAnd for be_u16 {
    type Output = be_u16;

    fn bitand(self, rhs: Self) -> Self::Output {
        be_u16(self.0 & rhs.0)
    }
}

impl BitAnd<u16> for be_u16 {
    type Output = be_u16;

    fn bitand(self, rhs: u16) -> Self::Output {
        be_u16(self.0 & rhs.to_be())
    }
}

impl BitAnd<be_u16> for u16 {
    type Output = be_u16;

    fn bitand(self, rhs: be_u16) -> Self::Output {
        be_u16(self.to_be() & rhs.0)
    }
}
