mod config;
mod healthcheck;
mod sanity;
mod storage;

use anyhow::Context;
use clap::Parser;
use config::Config;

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

    let filename = sanity::export_dataset(&config, &client).context("Failed to export dataset")?;

    storage::upload(&config, &filename).context("Failed to upload to S3")?;

    std::fs::remove_file(&filename).context("Failed to delete local export file")?;

    tracing::info!("Deleted local file {}", filename);

    // Only reached when everything above succeeded: tell the monitoring service.
    healthcheck::ping(&config, &client);

    Ok(())
}
