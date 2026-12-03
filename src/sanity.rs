use crate::config::Config;
use anyhow::Context;

pub fn export_dataset(
    config: &Config,
    client: &reqwest::blocking::Client,
) -> anyhow::Result<String> {
    let url = format!(
        "https://{}.api.sanity.io/v2021-06-07/data/export/{}",
        config.sanity_project_id, config.sanity_dataset
    );

    tracing::info!("Sanity export URL: {}", url);

    let mut response = client
        .get(&url)
        .bearer_auth(&config.sanity_token)
        .send()
        .context("Failed to send request")?;
    tracing::info!("Sanity export status: {}", response.status());

    if !response.status().is_success() {
        anyhow::bail!("Sanity export failed with status {}", response.status());
    }

    let filename: String = format!(
        "export-{}.ndjson",
        chrono::Utc::now().format("%Y-%m-%d-%H-%M-%S")
    );

    let mut file = std::fs::File::create(&filename).context("Could not create file")?;

    response
        .copy_to(&mut file)
        .context("Could not write file")?;

    Ok(filename)
}
