use afpacket::tokio::RawPacketStream;
use tokio::io::AsyncReadExt;
use tokio::io::AsyncWriteExt;
mod ethernet;
mod mac;
mod utility;

#[tokio::main]
async fn main() {
    let mut eth1_rs = RawPacketStream::new().unwrap();
    eth1_rs.bind("eth1").unwrap();
    let eth1 = Interface {
        name: "eth1".into(),
        mac: [0; 6],
        raw_stream: eth1_rs,
    };

    let mut eth2_rs = RawPacketStream::new().unwrap();
    eth2_rs.bind("eth2").unwrap();
    let eth2 = Interface {
        name: "eth2".into(),
        mac: [0; 6],
        raw_stream: eth2_rs,
    };

    let mut eth1_clone = eth1.clone();
    let mut eth2_clone = eth2.clone();

    let handle_eth1 = tokio::spawn(async move {
        loop {
            let mut buf = [0u8; 2048];
            match eth1_clone.raw_stream.read(&mut buf).await {
                Ok(size) => {
                    if size > 0 {
                        println!("Received {} bytes on {}", size, eth1_clone.name);
                        println!("Data: {:?}", &buf[..size]);
                        eth2_clone.raw_stream.write_all(&buf[..size]).await.unwrap();
                        // Process the packet here
                    }
                }
                Err(e) => eprintln!("Error reading from {}: {}", eth1_clone.name, e),
            }
        }
    });

    let mut eth1_clone = eth1.clone();
    let mut eth2_clone = eth2.clone();

    let handle_eth2 = tokio::spawn(async move {
        loop {
            let mut buf = [0u8; 2048];
            match eth2_clone.raw_stream.read(&mut buf).await {
                Ok(size) => {
                    if size > 0 {
                        println!("Received {} bytes on {}", size, eth2_clone.name);
                        println!("Data: {:?}", &buf[..size]);
                        eth1_clone.raw_stream.write_all(&buf[..size]).await.unwrap();
                        // Process the packet here
                    }
                }
                Err(e) => eprintln!("Error reading from {}: {}", eth2_clone.name, e),
            }
        }
    });

    tokio::select! {
        _ = handle_eth1 => {},
        _ = handle_eth2 => {},
    }
}

#[derive(Clone)]
pub struct Interface {
    pub name: String,
    pub mac: [u8; 6],
    pub raw_stream: RawPacketStream,
}
