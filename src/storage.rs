use crate::config::Config;
use anyhow::Context;

pub fn upload(config: &Config, filename: &str) -> anyhow::Result<()> {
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
