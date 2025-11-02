use crate::vlan::VlanId;
use serde_derive::{Deserialize, Serialize};
use std::collections::HashMap;
use std::net::IpAddr;

/// メイン設定構造体
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    pub interfaces: HashMap<String, InterfaceType>,
    pub vlans: HashMap<VlanId, VlanConfig>,
}

/// インターフェースタイプ（物理 or VLAN）
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum InterfaceType {
    Physical(PhysicalInterface),
    Vlan(RouteportConfig),
}

/// キャプチャ手法の選択
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CaptureMethod {
    /// AF_PACKET socket (default)
    AfPacket,
    // AF_XDP socket (high performance)
    // AfXdp,
    // 将来的な拡張用
    // DPDK,
    // PcapLibrary,
}

impl Default for CaptureMethod {
    fn default() -> Self {
        CaptureMethod::AfPacket
    }
}

/// 物理インターフェース設定
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PhysicalInterface {
    pub description: Option<String>,
    #[serde(default)]
    pub capture_method: CaptureMethod,
    #[serde(flatten)]
    pub state: SwitchportState,
}

/// スイッチポート状態（L2 or L3）
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "mode", rename_all = "lowercase")]
pub enum SwitchportState {
    Switchport(SwitchportConfig),
    Routed(RouteportConfig),
}

/// スイッチポート（L2）設定
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SwitchportConfig {
    #[serde(default = "default_native_vlan")]
    pub native_vlan: VlanId,
    #[serde(default)]
    pub allowed_vlans: Vec<VlanId>,
}

fn default_native_vlan() -> VlanId {
    VlanId::try_from(1).unwrap()
}

/// ルーテッドポート（L3）設定
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RouteportConfig {
    pub ip_address: Option<IpAddr>,
    // 将来的な拡張用フィールド
    // pub subnet_mask: Option<IpAddr>,
    // pub routing_protocol: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct VlanConfig {
    pub name: Option<String>,
    pub description: Option<String>,
}

/// 設定ファイルの読み込み
pub fn load_config(path: &str) -> Result<Config, Box<dyn std::error::Error>> {
    let config_str = std::fs::read_to_string(path)?;
    let config: Config = toml::from_str(&config_str)?;
    Ok(config)
}
