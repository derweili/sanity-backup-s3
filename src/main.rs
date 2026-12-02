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
    println!("Endpoint:  {}", config.s3_endpoint);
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

    let filename: String = format!("export-{}.ndjson", chrono::Utc::now().format("%Y-%m-%d-%H-%M-%S"));

    let mut file = std::fs::File::create(&filename).expect("Could not create file");

    response.copy_to(&mut file).expect("Could not write file");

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
    .expect("Invalid S3 credentials");

    let bucket = s3::Bucket::new(&config.s3_bucket, region, credentials)
        .expect("Could not set up S3 bucket");

    let s3_filename = format!("{}/{}", config.s3_prefix, filename);

    let mut file = std::fs::File::open(&filename).expect("Could not open file");
    
    bucket
        .put_object_stream(&mut file, &s3_filename)
        .expect("Failed to upload file to S3");

    // TODO(human): Milestone 3, step 4 — delete the local export file now that it is safely on S3.

    std::fs::remove_file(&filename).expect("Failed to delete local export file");
}
