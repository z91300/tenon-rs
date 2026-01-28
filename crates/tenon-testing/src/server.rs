//! Test server for HTTP testing

use salvo::http::HeaderMap;
use salvo::prelude::*;
use serde::de::DeserializeOwned;
use tenon_core::error::{AppError, Result};

/// Test server for HTTP testing
pub struct TestServer {
    #[allow(dead_code)]
    router: Router,
}

impl TestServer {
    /// Create a new test server with the given router
    pub fn new(router: Router) -> Self {
        Self { router }
    }
}

/// Test response wrapper with convenience methods
pub struct TestResponse {
    status: StatusCode,
    headers: HeaderMap,
    body: Vec<u8>,
}

impl TestResponse {
    /// Create a new test response
    pub fn new(status: StatusCode, headers: HeaderMap, body: Vec<u8>) -> Self {
        Self { status, headers, body }
    }

    /// Get the status code
    pub fn status(&self) -> StatusCode {
        self.status
    }

    /// Check if the status is successful (2xx)
    pub fn is_success(&self) -> bool {
        self.status.is_success()
    }

    /// Check if the status matches
    pub fn is_status(&self, expected: StatusCode) -> bool {
        self.status == expected
    }

    /// Get a header value
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v: &salvo::http::HeaderValue| v.to_str().ok())
    }

    /// Get the response body as text
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).to_string()
    }

    /// Get the response body as JSON
    pub fn json<T: DeserializeOwned>(&self) -> Result<T> {
        serde_json::from_slice(&self.body)
            .map_err(|e| AppError::internal(format!("Failed to parse JSON: {}", e)))
    }

    /// Get the response body as bytes
    pub fn bytes(&self) -> &[u8] {
        &self.body
    }

    /// Assert status code
    pub fn assert_status(self, expected: StatusCode) -> Self {
        assert_eq!(self.status, expected, "Unexpected status code");
        self
    }

    /// Assert success (2xx)
    pub fn assert_success(self) -> Self {
        assert!(self.is_success(), "Expected success status, got {}", self.status);
        self
    }

    /// Assert not found (404)
    pub fn assert_not_found(self) -> Self {
        self.assert_status(StatusCode::NOT_FOUND)
    }

    /// Assert unauthorized (401)
    pub fn assert_unauthorized(self) -> Self {
        self.assert_status(StatusCode::UNAUTHORIZED)
    }

    /// Assert bad request (400)
    pub fn assert_bad_request(self) -> Self {
        self.assert_status(StatusCode::BAD_REQUEST)
    }
}
