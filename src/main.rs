use anyhow::Result;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use serde::Deserialize;
use shuttle_axum::axum::{extract::State, routing::get, Router};
use shuttle_axum::AxumService;
use shuttle_runtime::SecretStore;
use std::{path::PathBuf, process::Stdio, sync::Arc};
use tokio::{
    fs,
    process::Command,
    sync::Mutex,
    time::{sleep, Duration},
};
use tracing::{error, info};

// 1. App State
#[derive(Clone)]
struct AppState {
    sub_content: Arc<Mutex<String>>,
}

// 2. Configuration
#[derive(Debug, Deserialize, Clone)]
struct AppConfig {
    #[serde(rename = "UID")]
    uid: String,
    #[serde(rename = "S_PATH")]
    s_path: String,
    #[serde(rename = "A_PORT")]
    a_port: u16,
    #[serde(rename = "A_DOMAIN")]
    a_domain: String,
    #[serde(rename = "A_AUTH")]
    a_auth: String,
    #[serde(rename = "CIP")]
    cip: String,
    #[serde(rename = "CPORT")]
    cport: u16,
    #[serde(rename = "NAME")]
    name: String,
    #[serde(rename = "MLKEM_S")]
    mlkem_s: String,
    #[serde(rename = "MLKEM_C")]
    mlkem_c: String,
    #[serde(rename = "M_AUTH")]
    m_auth: String,
}

impl AppConfig {
    fn from_secrets(secrets: &SecretStore) -> Result<Self, anyhow::Error> {
        Ok(Self {
            uid: secrets
                .get("UID")
                .unwrap_or_else(|| "75de94bb-b5cb-4ad4-b72b-251476b36f3a".to_string()),
            s_path: secrets
                .get("S_PATH")
                .unwrap_or_else(|| secrets.get("UID").unwrap_or_default()),
            a_port: secrets
                .get("A_PORT")
                .unwrap_or_else(|| "8080".to_string())
                .parse()?,
            a_domain: secrets.get("A_DOMAIN").unwrap_or_default(),
            a_auth: secrets.get("A_AUTH").unwrap_or_default(),
            cip: secrets
                .get("CIP")
                .unwrap_or_else(|| "cf.877774.xyz".to_string()),
            cport: secrets
                .get("CPORT")
                .unwrap_or_else(|| "443".to_string())
                .parse()?,
            name: secrets.get("NAME").unwrap_or_else(|| "Vls".to_string()),
            mlkem_s: secrets.get("MLKEM_S").unwrap_or_else(|| "mlkem768x25519plus.native.600s.ugygldXvD2pi5St4XBlF4Cgd-55qGCdaOrcJsxdIR5aHGFeYh-Dm1BDsSluXrHUmscV5n9_hPJ8zPfBP4HEgaA".to_string()),
            mlkem_c: secrets.get("MLKEM_C").unwrap_or_else(|| "mlkem768x25519plus.native.0rtt.h7xFrUkiWbhXfCNmehc209OOlXhUaPM-2bgKIQyRRLt7WXmEJFsY64QT8se8HcGNLNkKPlTGS1W5XIgRZfFVuNqATbcyuNa7O9BveTB5GaESadgUsWMCs-ugCyTG3WNonYlL0otGzxMEhnohNnkTnoCchQgVULxZAGZW8oYbaNcS-UUZJGhoSvBbz4gZj8RVqDQhd1ReD1E4IMFd2tANlCANZcyZJKykjPdCrqRxiDsxSHGwB6kB4UikaOEAzCSgXNZcJleylvJVkkg54sh4pnGfC0pXp2GjiZFe_cIFRGJJr4mlaCSHphsvecYzctZQiYw3p4xxxRsCtgpUQ2KWReg6YmZCBDy-ckYg8pNp5LtcZBRWE9nDZKVnbpOqL0s442XLqniTLuI1exkbjMJEz-vLIZSNXDA6DieyFyKOUPtFbjcutoq9QGxICAgmvpGn0Qw_JBVoBsJZqwG43wiBcedwBJotJ_SV7klDZEiF-Nud3OaNcmnJWDcEf3O2BiNknpcKbHmrstg8Y0y5kjtfMrau9NDNoiVidNtKtYwQXHA8ndVo15YutaGKs-N9YCavxYUX62fAunulLJAuc6KsDXs_rDlhrFMfxhumq6kNpZxC0vJsvVSQRcVmd-pi8gseXAUOY_zD2paGv2JEQilTtqlrh9cCn-GCP_cYErud-QSsRyCIz5dpGZdEggrPumAlQ4C5j4JniKYaELScBWQWK6E1Y1SPhQFsLgxJFSC9w0pNmIyfleSEEXcd9uOPdVvF0QpJ04dHHKO4r6ekTkkM4XZc7lp1pTwvB8B-tqmjl9Fu4kcgZ0PCQDqGLeq9U3kJUhBsxLhCH8zNzjtaeGooPZAdw_eCJ8dsQmXByaiAs4ofocko4HEfiWh1urqO5dxJMuS3f7WPs6BWthW5vXCuA3mJ_Go87GUY0XEilpE3OJvNNLiBoidadIFnOFI_fqfGGNhxseEGjdF1cLlEtpdLQjWxxcB1BNudQAdWc6tO1StI0KVQwQeFOYS7v3LK2usU1qQmH6UIbmiN5TtmVxodk8FM3xE6fvZZXON1POM_08KPU8QcoYATmUu_sRaWGrlFmTY59zZNoASc7zPHxJm66ZYOiVFcsSh-pmenuzCCa9UcvUSR-OxLNvi9XoZrWOy6n8iP26gnUmcygTQB0phUajxa6fa_85JF6adgD8ylDXiuGpbOchwokbwGbTUMGwmsBSnKDWKqRffDUPq-pZxQOXuwlblsEWUU87DJFHwI2eVKj9sjYVBzm7onKZpt9yRwCEUajIIggzwDRDQwlPil5MS1vWFd4TsIO4oLtbKrR3YK3Xp-kIeZBUMJBliBJfld0vDJNFMnWKXAE_gPySFO9blD8lGgsHKSSYCgF1VUx6B0nsS1nIPMIFvKB6CwKbeHh0gpR9YepBFm99ZAkRRH2Gu0Xtd59fWoOHRFDYVTWtWTA8gY0oxzE4gcFyePjxw0-7Ax2-gg_fnJZia1fwEAZmZnIAg28OAlRutOPVfLFDBIplSb2NCnsfh6tDcruSt6bZhPlwwDS8pggEKdudxNBkNPYeICnErthTVl5qYB_gQ".to_string()),
            m_auth: secrets.get("M_AUTH").unwrap_or_else(|| "ML-KEM-768, Post-Quantum".to_string()),
        })
    }
}

// 3. Web Handlers
async fn root_handler() -> &'static str {
    "Hello world!"
}

async fn sub_handler(State(state): State<AppState>) -> String {
    let content = state.sub_content.lock().await;
    content.clone()
}

// 4. Main Shuttle Service
#[shuttle_runtime::main]
async fn main(
    #[shuttle_runtime::Secrets] secrets: SecretStore,
) -> Result<AxumService, shuttle_runtime::Error> {
    // Tracing is automatically initialized by the shuttle-runtime

    // Load config
    let config =
        AppConfig::from_secrets(&secrets).map_err(|e| shuttle_runtime::Error::Custom(e.into()))?;
    info!("Configuration loaded: {:?}", config);
    let s_path = config.s_path.clone();

    // Initialize shared state
    let state = AppState {
        sub_content: Arc::new(Mutex::new("Initializing...".to_string())),
    };

    // Build router
    let router = Router::new()
        .route("/", get(root_handler))
        .route(&format!("/{}", s_path), get(sub_handler))
        .with_state(state.clone());

    // Background task
    tokio::spawn(async move {
        info!("Spawning background service task...");
        if let Err(e) = setup_and_run_services(config, state.sub_content).await {
            error!("Background task failed: {}", e);
        }
    });

    Ok(router.into())
}

// 5. Background Service Logic
async fn setup_and_run_services(config: AppConfig, sub_content: Arc<Mutex<String>>) -> Result<()> {
    let file_path = PathBuf::from("tmp");
    fs::create_dir_all(&file_path).await?;
    info!("'{}' directory ensured", file_path.display());

    // Download binaries
    download_binaries(&file_path).await?;

    // Generate xray config
    generate_xray_config(&file_path, config.a_port, &config.uid, &config.mlkem_s, &config.m_auth).await?;

    // Start xray
    info!("Attempting to start front (xray) process...");
    let front_child = Command::new(file_path.join("front"))
        .arg("-c")
        .arg(file_path.join("config.json"))
        // .kill_on_drop(true) // 注释掉以测试
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    info!(
        "front (xray) process spawned with PID: {}",
        front_child.id().unwrap_or(0)
    );
    sleep(Duration::from_secs(1)).await;

    // Start cloudflared
    let boot_log_path = file_path.join("boot.log");
    let mut cloudflared_cmd = build_cloudflared_command(&file_path, &config, &boot_log_path);

    info!("Attempting to start backend (cloudflared) process...");
    let backend_child = cloudflared_cmd//.kill_on_drop(true) // 注释掉以测试
        .spawn()?;
    info!(
        "backend (cloudflared) process spawned with PID: {}",
        backend_child.id().unwrap_or(0)
    );
    sleep(Duration::from_secs(5)).await;

    // Extract domain and generate subscription
    info!("Attempting to extract domain...");
    let domain = extract_domain_from_log(&boot_log_path, &config).await?;
    info!("Successfully extracted domain: {}", domain);

    let final_sub = generate_sub_content(&domain, &config).await?;
    info!("Generated subscription link (pre-encoding): {}", final_sub);

    let mut content_guard = sub_content.lock().await;
    *content_guard = STANDARD.encode(&final_sub);
    info!("Subscription content updated and encoded.");

    Ok(())
}

async fn download_binaries(target_dir: &PathBuf) -> Result<()> {
    let arch = if cfg!(target_arch = "aarch64") || cfg!(target_arch = "arm") {
        "arm"
    } else {
        "amd"
    };
    info!("Detected architecture: {}", arch);

    let files_to_download = [
        ("front", format!("https://{}.dogchild.eu.org/front", arch)),
        (
            "backend",
            format!("https://{}.dogchild.eu.org/backend", arch),
        ),
    ];

    for (name, url) in files_to_download {
        let dest_path = target_dir.join(name);
        if dest_path.exists() {
            info!("'{}' already exists, skipping download.", name);
            continue;
        }
        info!("Downloading '{}' from '{}'...", name, url);
        let response = reqwest::get(&url).await?;
        let content = response.bytes().await?;
        tokio::fs::write(&dest_path, &content).await?;
        info!("Successfully wrote '{}' to disk.", name);

        // In Unix-like systems, set executable permissions
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let perms = std::fs::Permissions::from_mode(0o777);
            tokio::fs::set_permissions(&dest_path, perms).await?;
            info!("Set executable permissions for '{}'", name);
        }
    }
    Ok(())
}

async fn generate_xray_config(target_dir: &PathBuf, port: u16, uid: &str, mlkem_s: &str, m_auth: &str) -> Result<()> {
    let config = serde_json::json!({
        "log": { "access": "/dev/null", "error": "/dev/null", "loglevel": "none" },
        "inbounds": [
            { "port": port, "protocol": "vless", "settings": { "clients": [{ "id": uid, "flow": "xtls-rprx-vision" }], "decryption": "none", "fallbacks": [{ "dest": 3001 }, { "path": "/vla", "dest": 3002 }] }, "streamSettings": { "network": "tcp" } },
            { "port": 3001, "listen": "127.0.0.1", "protocol": "vless", "settings": { "clients": [{ "id": uid }], "decryption": "none" }, "streamSettings": { "network": "tcp", "security": "none" } },
            { "port": 3002, "listen": "127.0.0.1", "protocol": "vless", "settings": { "clients": [{ "id": uid }], "decryption": mlkem_s, "selectedAuth": m_auth }, "streamSettings": { "network": "ws", "security": "none", "wsSettings": { "path": "/vla" } }, "sniffing": { "enabled": true, "destOverride": ["http", "tls", "quic"], "metadataOnly": false } },
        ],
        "dns": { "servers": ["https+local://8.8.8.8/dns-query"] },
        "outbounds": [ { "protocol": "freedom", "tag": "direct" }, { "protocol": "blackhole", "tag": "block" } ]
    });
    let config_path = target_dir.join("config.json");
    tokio::fs::write(config_path, serde_json::to_string_pretty(&config)?).await?;
    info!("Generated xray config.json");
    Ok(())
}

fn build_cloudflared_command(
    target_dir: &PathBuf,
    config: &AppConfig,
    log_path: &PathBuf,
) -> Command {
    let mut cmd = Command::new(target_dir.join("backend"));
    cmd.arg("tunnel");
    if !config.a_auth.is_empty() && !config.a_domain.is_empty() {
        info!("Using token authentication for cloudflared");
        cmd.arg("--edge-ip-version")
            .arg("auto")
            .arg("--no-autoupdate")
            .arg("--protocol")
            .arg("http2")
            .arg("run")
            .arg("--token")
            .arg(&config.a_auth);
    } else {
        info!("Using quick tunnel for cloudflared");
        cmd.arg("--edge-ip-version")
            .arg("auto")
            .arg("--no-autoupdate")
            .arg("--protocol")
            .arg("http2")
            .arg("--logfile")
            .arg(log_path)
            .arg("--loglevel")
            .arg("info")
            .arg("--url")
            .arg(format!("http://localhost:{}", config.a_port));
    }
    cmd
}

async fn extract_domain_from_log(log_path: &PathBuf, config: &AppConfig) -> Result<String> {
    if !config.a_domain.is_empty() {
        return Ok(config.a_domain.clone());
    }

    for i in 0..5 {
        // Retry up to 5 times
        if let Ok(content) = tokio::fs::read_to_string(log_path).await {
            info!("Cloudflared log content (attempt {}):\n{}", i + 1, content);
            if let Some(domain) = content.lines().find_map(|line| {
                line.split("trycloudflare.com")
                    .next()
                    .and_then(|s| s.split_whitespace().last())
                    .map(|s| format!("{}.trycloudflare.com", s.trim_end_matches('.')))
            }) {
                return Ok(domain);
            }
        }
        info!("Domain not found in log, waiting 2 seconds to retry...");
        sleep(Duration::from_secs(2)).await;
    }
    Err(anyhow::anyhow!(
        "Failed to extract domain from cloudflared log after multiple attempts."
    ))
}

async fn generate_sub_content(domain: &str, config: &AppConfig) -> Result<String> {
    let isp = fetch_isp_info()
        .await
        .unwrap_or_else(|_| "Unknown-ISP".to_string());
    let sub_text = format!(
        "vless://{}@{}:{}?encryption={}&security=tls&sni={}&fp=chrome&type=ws&host={}&path=%2Fvla%3Fed%3D2560#{}",
        config.uid, config.cip, config.cport, config.mlkem_c, domain, domain, format!("{}-{}", config.name, isp)
    );
    Ok(sub_text)
}

async fn fetch_isp_info() -> Result<String> {
    #[derive(Deserialize)]
    struct Meta {
        country_code: String,
        org: String,
    }
    let meta: Meta = reqwest::get("https://ipapi.co/json/")
        .await?
        .json()
        .await?;
    Ok(format!("{}-{}", meta.country_code, meta.org).replace(' ', "_"))
}
