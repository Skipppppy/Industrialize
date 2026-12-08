use serde::Deserialize;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
pub(crate) struct github_release {
    #[serde(rename = "tag_name")]
    pub(crate) _tag_name: String,
    #[serde(rename = "name")]
    pub(crate) _name: String,
    #[serde(rename = "assets")]
    _assets: Vec<release_asset>,
}

pub(crate) enum updater_error {
    Timeout,
    Request(reqwest::Error),
}

#[derive(Deserialize, Clone)]
pub(crate) struct release_asset {
    #[serde(rename = "name")]
    _name: String,
    #[serde(rename = "browser_download_url")]
    _browser_download_url: String,
    #[serde(rename = "digest")]
    _digest: Option<String>,
}

pub(crate) enum updater_message {
    Release(Result<github_release, String>),
    Download(Result<Vec<u8>, String>),
}

pub(crate) async fn _get_latest_release() -> Result<github_release, updater_error> {
    let _client = reqwest::Client::builder()
        .user_agent(concat!("IndustrializeLauncher/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(updater_error::Request)?;

    let _response = _client
        .get("https://api.github.com/repos/Skipppppy/Industrialize/releases/latest")
        .send()
        .await
        .map_err(|_error| {
            if _error.is_timeout() {
                updater_error::Timeout
            } else {
                updater_error::Request(_error)
            }
        })?
        .error_for_status()
        .map_err(updater_error::Request)?;

    let _release = _response.json::<github_release>().await.map_err(|_error| {
        if _error.is_timeout() {
            updater_error::Timeout
        } else {
            updater_error::Request(_error)
        }
    })?;

    Ok(_release)
}

pub(crate) fn _check_update(_current: &str, _latest: &str) -> bool {
    let _current = _current.strip_prefix("v").unwrap_or(_current);
    let _latest = _latest.strip_prefix("v").unwrap_or(_latest);

    match (
        semver::Version::parse(_current),
        semver::Version::parse(_latest),
    ) {
        (Ok(_current), Ok(_latest)) => _latest > _current,
        _ => false,
    }
}

pub(crate) fn _select_asset(_release: &github_release) -> Option<&release_asset> {
    let _name = if cfg!(target_os = "windows") {
        "industrialize-windows-x64.zip"
    } else if cfg!(target_os = "linux") {
        "industrialize-linux-x64.tar.gz"
    } else {
        return None;
    };

    _release._assets.iter().find(|_asset| _asset._name == _name)
}

pub(crate) async fn _download_asset(_asset: &release_asset) -> Result<Vec<u8>, String> {
    let _client = reqwest::Client::builder()
        .user_agent(concat!("IndustrializeLauncher/", env!("CARGO_PKG_VERSION")))
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|_error| _error.to_string())?;

    let _response = _client
        .get(&_asset._browser_download_url)
        .send()
        .await
        .map_err(|_error| _error.to_string())?
        .error_for_status()
        .map_err(|_error| _error.to_string())?;

    let _bytes = _response
        .bytes()
        .await
        .map_err(|_error| _error.to_string())?;

    let _digest = _asset
        ._digest
        .as_deref()
        .and_then(|_value| _value.strip_prefix("sha256:"))
        .ok_or("GitHub release does not provide SHA-256")?;

    let _hash = hex::encode(Sha256::digest(&_bytes));

    if _hash != _digest {
        return Err("SHA-256 verification failed".to_string());
    }

    Ok(_bytes.to_vec())
}

pub(crate) fn _start_release_check(_tx: tokio::sync::mpsc::UnboundedSender<updater_message>) {
    tokio::spawn(async move {
        let _result = _get_latest_release().await.map_err(|_error| match _error {
            updater_error::Timeout => "GitHub request timed out".to_string(),
            updater_error::Request(_error) => _error.to_string(),
        });

        let _ = _tx.send(updater_message::Release(_result));
    });
}

pub(crate) fn _start_download(
    _asset: release_asset,
    _tx: tokio::sync::mpsc::UnboundedSender<updater_message>,
) {
    tokio::spawn(async move {
        let _result = _download_asset(&_asset).await;
        let _ = _tx.send(updater_message::Download(_result));
    });
}
