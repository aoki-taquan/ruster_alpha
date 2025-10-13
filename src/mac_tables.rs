use crate::config;
use crate::iface::IfaceId;
use crate::mac::MacAddr;
use crate::vlan::VlanId;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub struct MacEntry {
    pub destination: MacLocation,
}

#[derive(Clone)]
pub enum MacLocation {
    // Local,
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

    fn add_entry(&self, mac: MacAddr, iface_id: IfaceId) {
        let mut table = self.table.lock().unwrap();
        table.insert(
            mac,
            MacEntry {
                destination: MacLocation::Remote(iface_id),
            },
        );
    }

    // TODO ポリシーによる設定
    pub fn learn_mac(&self, mac: MacAddr, iface_id: IfaceId) {
        match self.get_entry(&mac) {
            Some(_) => {
                dbg!(&mac, " already exists in MAC table, updating entry.");
                self.add_entry(mac, iface_id);
            }
            None => {
                // No existing entry, add new dynamic entry
                self.add_entry(mac, iface_id);
            }
        }
    }

    pub fn get_entry(&self, mac: &MacAddr) -> Option<MacEntry> {
        let table = self.table.lock().unwrap();
        table.get(mac).cloned()
    }
}

#[derive(Clone)]
pub struct MacTables {
    tables: Arc<Mutex<HashMap<VlanId, MacTable>>>,
}

impl MacTables {
    pub fn new(config: &config::Config) -> Self {
        let tables = Arc::new(Mutex::new(HashMap::new()));
        let mac_tables = Self { tables };

        for vlan_id in config.vlans.keys() {
            mac_tables.add_table(vlan_id.value());
        }

        mac_tables
    }

    pub fn get_table(&self, vlan_id: VlanId) -> Option<MacTable> {
        let tables = self.tables.lock().unwrap();
        tables.get(&vlan_id).cloned()
    }

    pub fn add_table(&self, vlan_id: u16) {
        let mut tables = self.tables.lock().unwrap();
        let vlan_id = VlanId::try_from(vlan_id).unwrap();
        tables.entry(vlan_id).or_insert_with(MacTable::new);
    }

    pub fn learn_mac(&self, mac: MacAddr, vlan_id: VlanId, iface_id: IfaceId) {
        if let Some(table) = self.get_table(vlan_id) {
            table.learn_mac(mac, iface_id);
        } else {
            eprintln!("VLAN ID {:?} does not exist in MAC tables", vlan_id);
            todo!(
                "VLAN ID {:?} does not exist in MAC tables　\n　適切なエラーハンドリングの追加 ",
                vlan_id
            );
        }
    }

    pub fn get_entry(&self, mac: &MacAddr, vlan_id: VlanId) -> Option<MacEntry> {
        if let Some(table) = self.get_table(vlan_id) {
            table.get_entry(mac)
        } else {
            None
        }
    }
}
