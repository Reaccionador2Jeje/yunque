//! DNS resolution using the operating system's configured resolver.

use std::net::SocketAddr;

use crate::Result;

/// Resolve a host name using the system-configured resolver.
///
/// The returned addresses use the supplied port. IP literals are accepted too.
pub async fn resolve(host: &str, port: u16) -> Result<Vec<SocketAddr>> {
    let addresses = tokio::net::lookup_host((host, port)).await?;
    let mut resolved: Vec<_> = addresses.collect();
    resolved.sort();
    resolved.dedup();

    if resolved.is_empty() {
        return Err(crate::YunqueError::Unavailable(format!(
            "no addresses found for {host}"
        )));
    }

    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn resolves_ip_literal() {
        let addresses = resolve("127.0.0.1", 8080).await.unwrap();
        assert!(addresses.contains(&"127.0.0.1:8080".parse().unwrap()));
    }
}
