use crate::ether;
use crate::iface::Iface;
use tokio::io::AsyncReadExt;

pub async fn capture_packets(
    mut iface: Iface,
    mac_tables: &crate::mac_tables::MacTables,
    ifaces: &mut crate::iface::IfaceTable,
) {
    loop {
        let mut buf = [0u8; 65536];
        match iface.raw_stream.read(&mut buf).await {
            Ok(size) => {
                let ether_frame = ether::EtherFrame::new(&buf[..size]);
                ether::pipeline(ether_frame, iface.id, mac_tables, ifaces).await;
            }
            Err(e) => {
                eprintln!("Error capturing packet: {}", e);
            }
        }
    }
}
