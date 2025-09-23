mod common;
use common::*;

#[test]
fn ping_static_arp_table() {
    build_container();
    clab_deploy("tests/clab/l2_switch_arp_static.clab.yml");

    let output = container_exec_ping("clab-l2_switch-client_1", "192.168.1.2", 3);
    assert!(output.status.success(), "ping failed: {:?}", output);

    let output = container_exec_ping("clab-l2_switch-client_2", "192.168.1.1", 3);
    assert!(output.status.success(), "ping failed: {:?}", output);

    clab_destroy("tests/clab/l2_switch_arp_static.clab.yml");
}
