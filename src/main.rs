mod ether;
mod iface;
mod mac;
mod mac_table;
mod packet_capture;
mod utility;
use futures::future;

use crate::iface::IfaceTable;

#[tokio::main]
async fn main() {
    let iface_names = vec!["eth1", "eth2"]; // Example interface names
    let ifaces = IfaceTable::init_ifaces(iface_names);
    let mac_table = mac_table::MacTable::new();
    mac_table.add_local_interfaces(&ifaces);

    let mut tasks = Vec::new();
    for iface in &ifaces {
        let mac_table = mac_table.clone(); // Clone the Arc for use in the async block
        let iface = iface.clone(); // Clone the interface for use in the async block
        let mut ifaces = ifaces.clone(); // Clone the InterfaceTable for use in the async block
        tasks.push(tokio::spawn(async move {
            packet_capture::capture_packets(iface, &mac_table, &mut ifaces).await;
        }));
    }
    future::join_all(tasks).await;
}
