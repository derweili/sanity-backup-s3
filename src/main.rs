use anyhow::Context;
use clap::Parser;

#[derive(Parser, Debug)]
struct Config {
    #[arg(long, env = "SANITY_PROJECT_ID")]
    sanity_project_id: String,

    #[arg(long, env = "SANITY_DATASET")]
    sanity_dataset: String,

    #[arg(long, env = "SANITY_TOKEN", hide_env_values = true)]
    sanity_token: String,

    #[arg(long, env = "S3_BUCKET")]
    s3_bucket: String,

    #[arg(long, env = "S3_REGION")]
    s3_region: String,

    #[arg(long, env = "S3_ENDPOINT")]
    s3_endpoint: String,

    #[arg(long, env = "S3_PREFIX")]
    s3_prefix: String,

    #[arg(long, env = "S3_ACCESS_KEY")]
    s3_access_key: String,

    #[arg(long, env = "S3_SECRET_KEY", hide_env_values = true)]
    s3_secret_key: String,

    /// URL that gets a POST request after a successful backup (healthchecks.io,
    /// Better Stack heartbeat, ...). Optional. Contains a secret token.
    #[arg(long, env = "HEALTHCHECK_URL", hide_env_values = true)]
    healthcheck_url: Option<String>,
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    dotenvy::dotenv().ok();
    let config = Config::parse(); // reads args + env, exits with an error if invalid

    // Print only the safe fields — never the token.
    tracing::info!(
        "Sanity:    project {} / dataset {}",
        config.sanity_project_id,
        config.sanity_dataset
    );
    tracing::info!(
        "S3:        bucket {} in {} (prefix {})",
        config.s3_bucket,
        config.s3_region,
        config.s3_prefix
    );
    tracing::info!("Endpoint:  {}", config.s3_endpoint);

    let client = reqwest::blocking::Client::new();

    let filename = export_dataset(&config, &client).context("Failed to export dataset")?;

    upload_to_s3(&config, &filename).context("Failed to upload to S3")?;

    std::fs::remove_file(&filename).context("Failed to delete local export file")?;

    tracing::info!("Deleted local file {}", filename);

    // Only reached when everything above succeeded: tell the monitoring service.
    healthcheck(&config, &client);

    Ok(())
}

fn export_dataset(config: &Config, client: &reqwest::blocking::Client) -> anyhow::Result<String> {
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

fn upload_to_s3(config: &Config, filename: &str) -> anyhow::Result<()> {
    let region = s3::Region::Custom {
        region: config.s3_region.clone(),
        endpoint: config.s3_endpoint.clone(),
    };

    let credentials = s3::creds::Credentials::new(
        Some(config.s3_access_key.as_str()),
        Some(config.s3_secret_key.as_str()),
        None,
        None,
        None,
    )
    .context("Invalid S3 credentials")?;

    let bucket = s3::Bucket::new(&config.s3_bucket, region, credentials)
        .context("Could not set up S3 bucket")?;

    let s3_filename = format!("{}/{}", config.s3_prefix, filename);

    let mut file = std::fs::File::open(filename).context("Could not open file")?;

    bucket
        .put_object_stream(&mut file, &s3_filename)
        .context("Failed to upload file to S3")?;

    tracing::info!("Uploaded {}", s3_filename);

    Ok(())
}

// TODO(human): this function can never fail — change its signature so it doesn't return a Result, and update the call in main().
fn healthcheck(config: &Config, client: &reqwest::blocking::Client) {
    // A failed ping is only a warning: the backup itself is safe on S3, and the
    // monitoring service will alert on the missing ping anyway.
    // An empty HEALTHCHECK_URL= counts as "not configured" (clap would pass it as Some("")).
    if let Some(healthcheck_url) = config
        .healthcheck_url
        .as_deref()
        .filter(|url| !url.is_empty())
    {
        let ping = client
            .post(healthcheck_url)
            .timeout(std::time::Duration::from_secs(10))
            .send()
            .and_then(|response| response.error_for_status());

        match ping {
            Ok(_) => tracing::info!("Healthcheck ping sent"),
            // without_url(): the URL contains a secret token, keep it out of the logs
            Err(error) => tracing::warn!("Healthcheck ping failed: {}", error.without_url()),
        }
    } else {
        tracing::info!("No HEALTHCHECK_URL configured, skipping healthcheck ping");
    }
}
