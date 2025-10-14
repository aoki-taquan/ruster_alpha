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

// VLAN分離のテスト
// 異なるVLANに所属するクライアント間では通信できないことを確認
#[test]
fn vlan_isolation() {
    let topo_file = "tests/clab/l2_switch_vlan.clab.yml";
    let client_1_vlan10 = "clab-l2_switch_vlan-client_1_vlan10";
    let client_2_vlan10 = "clab-l2_switch_vlan-client_2_vlan10";
    let client_1_vlan20 = "clab-l2_switch_vlan-client_1_vlan20";
    let client_2_vlan20 = "clab-l2_switch_vlan-client_2_vlan20";

    ensure_container_built();
    clab_deploy(topo_file);

    // VLAN 10内の通信は成功するべき
    let output = container_exec_ping(client_1_vlan10, "192.168.10.2", 3);
    assert!(
        output.status.success(),
        "ping within VLAN 10 failed: {:?}",
        output
    );

    let output = container_exec_ping(client_2_vlan10, "192.168.10.1", 3);
    assert!(
        output.status.success(),
        "ping within VLAN 10 failed: {:?}",
        output
    );

    // VLAN 20内の通信は成功するべき
    let output = container_exec_ping(client_1_vlan20, "192.168.20.2", 3);
    assert!(
        output.status.success(),
        "ping within VLAN 20 failed: {:?}",
        output
    );

    let output = container_exec_ping(client_2_vlan20, "192.168.20.1", 3);
    assert!(
        output.status.success(),
        "ping within VLAN 20 failed: {:?}",
        output
    );

    // 異なるVLAN間の通信は失敗するべき（IPアドレスは異なるが、仮に同じセグメントでも分離されるべき）
    // Note: ARPが失敗するため、ping自体がタイムアウトする
    // タイムアウトを短く設定（1回、1秒待機）
    let output = container_exec(
        client_1_vlan10,
        "ping",
        &["-c", "1", "-W", "1", "192.168.20.1"],
    );
    assert!(
        !output.status.success(),
        "ping across VLANs should fail but succeeded: {:?}",
        output
    );

    clab_destroy(topo_file);
}

// VLANトランクポートのテスト
// トランクポートを通じて複数のVLANが通信できることを確認
#[test]
fn vlan_trunk_port() {
    let topo_file = "tests/clab/l2_switch_vlan_trunk.clab.yml";
    let client_vlan10 = "clab-l2_switch_vlan_trunk-client_vlan10";
    let client_vlan20 = "clab-l2_switch_vlan_trunk-client_vlan20";
    let trunk_client = "clab-l2_switch_vlan_trunk-trunk_client";

    ensure_container_built();
    clab_deploy(topo_file);

    // アクセスポート(VLAN10) <-> トランクポート(VLAN10)の通信
    let output = container_exec_ping(client_vlan10, "192.168.10.2", 3);
    assert!(
        output.status.success(),
        "ping from access port (VLAN 10) to trunk port failed: {:?}",
        output
    );

    // トランクポート(VLAN10) <-> アクセスポート(VLAN10)の通信
    let output = container_exec(
        trunk_client,
        "ping",
        &["-c", "3", "-I", "eth1.10", "192.168.10.1"],
    );
    assert!(
        output.status.success(),
        "ping from trunk port (VLAN 10) to access port failed: {:?}",
        output
    );

    // アクセスポート(VLAN20) <-> トランクポート(VLAN20)の通信
    let output = container_exec_ping(client_vlan20, "192.168.20.2", 3);
    assert!(
        output.status.success(),
        "ping from access port (VLAN 20) to trunk port failed: {:?}",
        output
    );

    // トランクポート(VLAN20) <-> アクセスポート(VLAN20)の通信
    let output = container_exec(
        trunk_client,
        "ping",
        &["-c", "3", "-I", "eth1.20", "192.168.20.1"],
    );
    assert!(
        output.status.success(),
        "ping from trunk port (VLAN 20) to access port failed: {:?}",
        output
    );

    // トランク経由でも異なるVLAN間は通信できないことを確認
    let output = container_exec(
        trunk_client,
        "ping",
        &["-c", "1", "-W", "1", "-I", "eth1.10", "192.168.20.1"],
    );
    assert!(
        !output.status.success(),
        "ping across VLANs through trunk should fail but succeeded: {:?}",
        output
    );

    clab_destroy(topo_file);
}
