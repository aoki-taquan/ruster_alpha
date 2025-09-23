use crate::iface::{IfaceId, IfaceTable};
use crate::mac::MacAddr;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct MacEntry {
    pub entry_type: MacEntryType,
    pub destination: MacLocation,
}

#[derive(Clone)]
pub enum MacEntryType {
    Static,
    Dynamic,
}

#[derive(Clone)]
pub enum MacLocation {
    Local,
    Remote(IfaceId),
}

#[derive(Clone)]
pub struct MacTable {
    table: Arc<Mutex<HashMap<MacAddr, MacEntry>>>,
}

impl Deref for MacTable {
    type Target = Arc<Mutex<HashMap<MacAddr, MacEntry>>>;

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
    pub fn add_entry(&self, mac: MacAddr, entry: MacEntry) {
        let mut table = self.table.lock().unwrap();
        table.insert(mac, entry);
    }

    pub fn add_local_interfaces(&self, ifaces: &IfaceTable) {
        for iface in ifaces {
            let mac = iface.mac;
            let entry = MacEntry {
                entry_type: MacEntryType::Static,
                destination: MacLocation::Local,
            };
            self.add_entry(mac, entry);
        }
    }

    pub fn add_dynamic_entry(&self, mac: MacAddr, iface_id: IfaceId) {
        let mut table = self.table.lock().unwrap();
        table.insert(
            mac,
            MacEntry {
                entry_type: MacEntryType::Dynamic,
                destination: MacLocation::Remote(iface_id),
            },
        );
    }

    // TODO ポリシーによる設定
    pub fn learn_mac(&self, mac: MacAddr, iface_id: IfaceId) {
        match self.get_entry(&mac) {
            Some(existing_entry) => {
                match existing_entry.entry_type {
                    MacEntryType::Static => {
                        // Don't overwrite static entries
                        dbg!("Attempted to overwrite static entry, ignoring", &mac);
                    }
                    MacEntryType::Dynamic => {
                        // Overwrite dynamic entries
                        self.add_dynamic_entry(mac, iface_id);
                    }
                }
            }
            None => {
                // No existing entry, add new dynamic entry
                self.add_dynamic_entry(mac, iface_id);
            }
        }
    }

    pub fn get_entry(&self, mac: &MacAddr) -> Option<MacEntry> {
        let table = self.table.lock().unwrap();
        table.get(mac).cloned()
    }
}
