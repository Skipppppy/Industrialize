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
    .user_agent("IndustrializeLauncher/0.0.1")
    .build()?;

    let _release = _response.json::<github_release>().await?;
    Ok(_release)
}
