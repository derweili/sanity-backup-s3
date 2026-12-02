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
    let config = Config::parse(); // reads args + env, exits with an error if invalid

    // Print only the safe fields — never the token.
    println!("Sanity:    project {} / dataset {}", config.sanity_project_id, config.sanity_dataset);
    println!("S3:        bucket {} in {} (prefix {})", config.s3_bucket, config.s3_region, config.s3_prefix);
    println!("Endpoint:  {:?}", config.s3_endpoint);
    println!("Retention: {} days, dry run: {}", config.retention_days, config.dry_run);

    let url = format!(
        "https://{}.api.sanity.io/v2021-06-07/data/export/{}",
        config.sanity_project_id, config.sanity_dataset
    );

    println!("Sanity export URL: {}", url);

    let client = reqwest::blocking::Client::new();
    let mut response = client
        .get(&url)
        .bearer_auth(&config.sanity_token)
        .send()
        .expect("Failed to send request");
    println!("Sanity export status: {}", response.status());

    if !response.status().is_success() {
        eprintln!("Error: Sanity export failed with status {}", response.status());
        std::process::exit(1);
    }

    let filename = format!("export-{}.ndjson", chrono::Utc::now().format("%Y-%m-%d-%H-%M-%S"));

    let mut file = std::fs::File::create(&filename).expect("Could not create file");

    response.copy_to(&mut file).expect("Could not write file");
}
