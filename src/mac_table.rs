use crate::iface::IfaceId;
use crate::mac::MacAddr;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct MacTable {
    table: Arc<Mutex<HashMap<MacAddr, IfaceId>>>,
}

impl Deref for MacTable {
    type Target = Arc<Mutex<HashMap<MacAddr, IfaceId>>>;

    fn deref(&self) -> &Self::Target {
        &self.table
    }
}

impl DerefMut for MacTable {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.table
    }
}

impl MacTable {
    pub fn new() -> Self {
        Self {
            table: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub fn learn_mac(&self, mac: MacAddr, iface_id: IfaceId) {
        let mut table = self.table.lock().unwrap();
        table.entry(mac).or_insert(iface_id);
    }

    pub fn get_iface(&self, mac: &MacAddr) -> Option<IfaceId> {
        let table = self.table.lock().unwrap();
        table.get(mac).cloned()
    }
}
