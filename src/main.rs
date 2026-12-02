// TODO(human): Step 1 — define a `Config` struct that derives clap's `Parser`,
// with a single `project_id` field. Then parse it in main() and print it with {:?}.
use clap::Parser;

#[derive(Parser, Debug)]          // ← on the struct: makes it a CLI
struct Config {
    #[arg(long, env = "SANITY_PROJECT_ID")]
    sanity_project_id: String,

    #[arg(long, env = "SANITY_DATASET")]
    sanity_dataset: String,

    #[arg(long, env = "SANITY_TOKEN")]
    sanity_token: String,

    #[arg(long, env = "S3_BUCKET")]
    s3_bucket: String,

    #[arg(long, env = "S3_REGION")]
    s3_region: String,

    #[arg(long, env = "S3_ENDPOINT")]
    s3_endpoint: Option<String>,

    #[arg(long, env = "S3_PREFIX")]
    s3_prefix: String,

    #[arg(long)]
    dry_run: bool,

    #[arg(long, default_value_t = 30, env = "RETENTION_DAYS")]
    retention_days: u32,
}

fn main() {
    dotenvy::dotenv().ok();
    let g = Config::parse();     // reads args + env, exits with an error if invalid
    println!("{:?}", g);
}
