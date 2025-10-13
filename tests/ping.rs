mod common;
use common::*;

// arpが行えない場合に，クライアントにstaticでarpテーブルを設定することにより
// pingが通ることを確認する
// ethernetのUnicastは少なくとも動作していることを確認するテスト
#[test]
fn ping_static_arp_table() {
    let topo_file = "tests/clab/l2_switch_arp_static.clab.yml";
    let client1 = "clab-l2_switch_arp_static-client_1";
    let client2 = "clab-l2_switch_arp_static-client_2";

    ensure_container_built();
    clab_deploy(topo_file);

    let output = container_exec_ping(client1, "192.168.1.2", 3);
    assert!(output.status.success(), "ping failed: {:?}", output);

    let output = container_exec_ping(client2, "192.168.1.1", 3);
    assert!(output.status.success(), "ping failed: {:?}", output);

    clab_destroy(topo_file);
}

// Arpが行われることを前提にpingが通ることを確認する
// 同一セグメント内でArpも含めた通信(ブロードキャスト)が行えることを確認するテスト
#[test]
fn ping_same_segment() {
    let topo_file = "tests/clab/l2_switch.clab.yml";
    let client1 = "clab-l2_switch-client_1";
    let client2 = "clab-l2_switch-client_2";

    ensure_container_built();
    clab_deploy(topo_file);

    let output = container_exec_ping(client1, "192.168.1.2", 3);
    assert!(output.status.success(), "ping failed: {:?}", output);

    let output = container_exec_ping(client2, "192.168.1.1", 3);
    assert!(output.status.success(), "ping failed: {:?}", output);

    clab_destroy(topo_file);
}
