use afpacket::tokio::RawPacketStream;
use tokio::io::AsyncReadExt;
mod ethernet;
mod utility;

#[tokio::main]
async fn main() {
    let mut ps = RawPacketStream::new().unwrap();
    loop {
        let mut buf = [0u8; 1500];
        let i = ps.read(&mut buf).await.unwrap();
        let ethernet_frame = ethernet::EthernetFrame::new(&buf[0..i]);
        println!("{:?}", ethernet_frame);
    }
}
