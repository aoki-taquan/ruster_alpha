mod af_packet;
mod config;
mod ether;
mod iface;
mod mac;
mod mac_tables;
mod packet_capture;
mod utility;
mod vlan;
use futures::future;

use crate::iface::IfaceTable;

#[tokio::main]
async fn main() {
    let config = config::load_config("config.toml").unwrap();

    let ifaces = IfaceTable::init_ifaces(&config);
    let mac_tables = mac_tables::MacTables::new(&config);

    let mut tasks = Vec::new();
    for iface in &ifaces {
        let mac_tables = mac_tables.clone(); // Clone the Arc for use in the async block
        let iface = iface.clone(); // Clone the interface for use in the async block
        let mut ifaces = ifaces.clone(); // Clone the InterfaceTable for use in the async block
        tasks.push(tokio::spawn(async move {
            packet_capture::capture_packets(iface, &mac_tables, &mut ifaces).await;
        }));
    }
    future::join_all(tasks).await;
}
