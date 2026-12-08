use serde::Deserialize;

#[derive(Deserialize)]
pub(crate) struct github_release {
    #[serde(rename = "tag_name")]
    pub(crate) _tag_name: String,
    #[serde(rename = "name")]
    pub(crate) _name: String,
    #[serde(rename = "assets")]
    _assets: Vec<release_asset>,
}

#[derive(Deserialize)]
pub(crate) struct release_asset {
    #[serde(rename = "name")]
    _name: String,
    #[serde(rename = "browser_download_url")]
    _browser_download_url: String,
}

pub(crate) async fn _get_latest_release() -> Result<github_release, reqwest::Error> {
    let _client = reqwest::Client::builder()
        .user_agent(concat!("IndustrializeLauncher/", env!("CARGO_PKG_VERSION")))
        .build()?;

    let _response = _client
        .get("https://api.github.com/repos/Skipppppy/Industrialize/releases/latest")
        .send()
        .await?
        .error_for_status()?;
    let _release = _response.json::<github_release>().await?;
    Ok(_release)
}

pub(crate) _check_update(_current: &str, _latest: &str) -> bool {
    let _current = _current.strip_prefix("v").unwrap_or(_current);
    let _latest = _latest.strip_prefix("v").unwrap_or(_latest);
    let _current = semver::Version::parse(_current).unwrap();
    let _latest = semver::Version::parse(_latest).unwrap();

    _latest > _current
}
