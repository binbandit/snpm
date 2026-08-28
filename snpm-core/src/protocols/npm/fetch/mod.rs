mod request;
mod response;

use crate::config::OfflineMode;
use crate::console;
use crate::http::{RetryPolicy, is_retryable_error, with_retry};
use crate::registry::RegistryPackage;
use crate::{Result, SnpmConfig, SnpmError};

use reqwest::Client;
use std::time::Instant;

use request::{build_request, registry_url};
use response::handle_registry_response;

pub(super) async fn fetch_registry_package(
    config: &SnpmConfig,
    client: &Client,
    name: &str,
    protocol_name: &str,
    offline_mode: OfflineMode,
) -> Result<RegistryPackage> {
    if let Some(cached) = response::load_cached_package(config, name, offline_mode) {
        return Ok(cached);
    }

    if matches!(offline_mode, OfflineMode::Offline) {
        return Err(SnpmError::OfflineRequired {
            resource: format!("package metadata for {}", name),
        });
    }

    let url = registry_url(config, protocol_name, name);

    console::verbose(&format!(
        "registry request: name={} protocol={} url={}",
        name, protocol_name, url
    ));
    let started = Instant::now();

    let retry_label = format!("metadata {}", name);
    let response = with_retry(RetryPolicy::metadata(), &retry_label, || {
        let request = build_request(config, client, name, &url);
        async move {
            // Only a retryable status becomes an error here. A 404 and other
            // client errors carry meaning that `handle_registry_response`
            // reports, so they pass through untouched.
            let response = request.send().await?;
            match response.error_for_status_ref() {
                Err(error) if is_retryable_error(&error) => Err(error),
                _ => Ok(response),
            }
        }
    })
    .await
    .map_err(|source| SnpmError::Http {
        url: url.clone(),
        source,
    })?;

    let status = response.status();
    console::verbose(&format!(
        "registry response: name={} status={} in {:.3}s",
        name,
        status.as_u16(),
        started.elapsed().as_secs_f64()
    ));

    handle_registry_response(config, name, &url, response).await
}
