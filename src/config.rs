use clap::Parser;

#[derive(Parser, Debug)]
pub struct Config {
    #[arg(long, env = "SANITY_PROJECT_ID")]
    pub sanity_project_id: String,

    #[arg(long, env = "SANITY_DATASET")]
    pub sanity_dataset: String,

    #[arg(long, env = "SANITY_TOKEN", hide_env_values = true)]
    pub sanity_token: String,

    #[arg(long, env = "S3_BUCKET")]
    pub s3_bucket: String,

    #[arg(long, env = "S3_REGION")]
    pub s3_region: String,

    #[arg(long, env = "S3_ENDPOINT")]
    pub s3_endpoint: String,

    #[arg(long, env = "S3_PREFIX")]
    pub s3_prefix: String,

    #[arg(long, env = "S3_ACCESS_KEY")]
    pub s3_access_key: String,

    #[arg(long, env = "S3_SECRET_KEY", hide_env_values = true)]
    pub s3_secret_key: String,

    /// URL that gets a POST request after a successful backup (healthchecks.io,
    /// Better Stack heartbeat, ...). Optional. Contains a secret token.
    #[arg(long, env = "HEALTHCHECK_URL", hide_env_values = true)]
    pub healthcheck_url: Option<String>,
}
