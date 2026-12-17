//! HTTP and HTTPS client built on reqwest with rustls-backed TLS.

use yunque_core::{Result, YunqueError};

/// A reusable asynchronous HTTP client.
///
/// HTTPS certificate validation is enabled by the underlying client defaults.
pub struct HttpClient {
    client: reqwest::Client,
}

/// A fully buffered HTTP response.
#[derive(Debug, Clone)]
pub struct HttpResponse {
    /// Numeric HTTP status code.
    pub status: u16,
    /// Response Content-Type, when present and valid.
    pub content_type: Option<String>,
    /// Raw response body bytes.
    pub body: Vec<u8>,
}

impl HttpClient {
    /// Create a client using secure library defaults.
    pub fn new() -> Result<Self> {
        let client = reqwest::Client::builder()
            .https_only(false)
            .build()
            .map_err(|error| YunqueError::Http(error.to_string()))?;
        Ok(Self { client })
    }

    /// Create a client that sends outbound HTTP(S) requests through a proxy.
    ///
    /// The proxy URL is validated by reqwest. HTTPS certificate validation
    /// for the destination remains enabled.
    pub fn with_proxy(proxy_url: &str) -> Result<Self> {
        let proxy = reqwest::Proxy::all(proxy_url)
            .map_err(|error| YunqueError::InvalidInput(error.to_string()))?;
        let client = reqwest::Client::builder()
            .proxy(proxy)
            .build()
            .map_err(|error| YunqueError::Http(error.to_string()))?;
        Ok(Self { client })
    }

    /// Send an HTTP GET request.
    pub async fn get(&self, url: &str) -> Result<HttpResponse> {
        let response = self
            .client
            .get(url)
            .send()
            .await
            .map_err(|error| YunqueError::Http(error.to_string()))?;

        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let body = response
            .bytes()
            .await
            .map_err(|error| YunqueError::Http(error.to_string()))?
            .to_vec();

        Ok(HttpResponse {
            status,
            content_type,
            body,
        })
    }

    /// Send an HTTP POST request with a caller-supplied content type and body.
    pub async fn post(&self, url: &str, content_type: &str, body: Vec<u8>) -> Result<HttpResponse> {
        let response = self
            .client
            .post(url)
            .header(reqwest::header::CONTENT_TYPE, content_type)
            .body(body)
            .send()
            .await
            .map_err(|error| YunqueError::Http(error.to_string()))?;

        let status = response.status().as_u16();
        let response_content_type = response
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let response_body = response
            .bytes()
            .await
            .map_err(|error| YunqueError::Http(error.to_string()))?
            .to_vec();

        Ok(HttpResponse {
            status,
            content_type: response_content_type,
            body: response_body,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_proxy_url() {
        assert!(HttpClient::with_proxy("not a proxy URL").is_err());
    }
}
