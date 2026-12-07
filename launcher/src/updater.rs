use serde::Deserialize;

#[derive(Deserialize)]
struct github_release {
    #[serde(rename = "tag_name")]
    _tag_name: String,
    #[serde(rename = "name")]    
    _name: String,
    #[serde(rename = "assets")]
    _assets: Vec<release_asset>,    
}

#[derive(Deserialize)]
struct release_asset {
    #[serde(rename = "name")]    
    _name: String,
    #[serde(rename = "browser_download_url")]
    _browser_download_url: String,
}

async fn _get_latest_release() -> Result<github_release, reqwest::Error> {
    let _response = reqwest::get("https://api.github.com/repos/Skipppppy/Industrialize/releases/latest").await?.error_for_status()?;
    let _release = _response.json::<github_release>().await?;
    Ok(_release)
}