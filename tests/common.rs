use std::process::ExitStatus;
use std::sync::Once;

static INIT: Once = Once::new();

/// Ensures the container is built only once across all tests
pub fn ensure_container_built() {
    INIT.call_once(|| {
        build_container();
    });
}

fn build_container() {
    // docker build . -t  ruster-alpha
    std::process::Command::new("docker")
        .arg("build")
        .arg(".")
        .arg("-t")
        .arg("ruster-alpha")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .expect("failed to execute docker build");
}

/// containerlab の起動(リデプロイ)
// 手動等ですでに起動している場合があるためredeployを使う
pub fn clab_deploy(topofile: &str) {
    let status = std::process::Command::new("clab")
        .arg("redeploy")
        .arg("-t")
        .arg(topofile)
        // containerlabのデプロイのログが流れるため
        .stderr(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .expect("failed to execute clab deploy");

    if !ExitStatus::success(&status) {
        panic!("clab deploy failed");
    }

    // 全てのコンテナが起動するまで待つ
    wait_until_all_running(
        topofile,
        std::time::Duration::from_secs(120),
        std::time::Duration::from_millis(500),
    );
}

/// containerlab の停止
pub fn clab_destroy(topofile: &str) {
    std::process::Command::new("clab")
        .arg("destroy")
        .arg("-t")
        .arg(topofile)
        // containerlabの停止のログが流れるため
        .stderr(std::process::Stdio::null())
        .status()
        .expect("failed to execute clab destroy");
}

pub fn container_exec(container_name: &str, command: &str, args: &[&str]) -> std::process::Output {
    std::process::Command::new("docker")
        .arg("exec")
        .arg(container_name)
        .arg(command)
        .args(args)
        .output()
        .expect("failed to execute command in container")
}

pub fn container_exec_ping(
    container_name: &str,
    target_ip: &str,
    count: u32,
) -> std::process::Output {
    container_exec(
        container_name,
        "ping",
        &["-c", &count.to_string(), target_ip],
    )
}

/// `clab inspect -t <topo> --format json` をポーリングし、全ノードの state=="running" になるまで待つ
fn wait_until_all_running(
    topofile: &str,
    timeout: std::time::Duration,
    interval: std::time::Duration,
) {
    let start = std::time::Instant::now();
    loop {
        if start.elapsed() > timeout {
            panic!("timeout waiting for all containers to be running");
        }

        let inspect = std::process::Command::new("clab")
            .arg("inspect")
            .arg("-t")
            .arg(topofile)
            .arg("--format")
            .arg("json")
            .output()
            .expect("failed to execute clab inspect");

        if !inspect.status.success() {
            // 立ち上がり直後などで失敗する場合があるので、少し待ってリトライ
            std::thread::sleep(interval);
            continue;
        }

        let stdout = String::from_utf8_lossy(&inspect.stdout);
        // 期待フォーマット: { "<lab_name>": [ { state: "running", ... }, ... ] }
        let v: serde_json::Value = match serde_json::from_str(&stdout) {
            Ok(v) => v,
            Err(_) => {
                std::thread::sleep(interval);
                continue;
            }
        };

        // 最上位の最初のキーの配列を取り出す
        let all_running = v
            .as_object()
            .and_then(|map| {
                map.values()
                    .next()
                    .and_then(|arr| arr.as_array())
                    .map(|nodes| {
                        nodes
                            .iter()
                            .all(|n| n.get("state").and_then(|s| s.as_str()) == Some("running"))
                    })
            })
            .unwrap_or(false);

        if all_running {
            return;
        }

        std::thread::sleep(interval);
    }
}
