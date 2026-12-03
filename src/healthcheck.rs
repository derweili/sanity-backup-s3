use crate::config::Config;

pub fn ping(config: &Config, client: &reqwest::blocking::Client) {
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
