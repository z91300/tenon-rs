//! Stub mailer for testing

use async_trait::async_trait;
use std::sync::{Arc, RwLock};
use tenon_core::error::Result;
use tenon_core::traits::{Email, MailerBackend};

/// Stub mailer that stores emails in memory for testing
pub struct StubMailer {
    deliveries: Arc<RwLock<Vec<Email>>>,
}

impl StubMailer {
    /// Create a new stub mailer
    pub fn new() -> Self {
        Self {
            deliveries: Arc::new(RwLock::new(Vec::new())),
        }
    }

    /// Get all delivered emails
    pub fn deliveries(&self) -> Vec<Email> {
        self.deliveries.read().unwrap().clone()
    }

    /// Get the last delivered email
    pub fn last_delivery(&self) -> Option<Email> {
        self.deliveries.read().unwrap().last().cloned()
    }

    /// Get the number of delivered emails
    pub fn delivery_count(&self) -> usize {
        self.deliveries.read().unwrap().len()
    }

    /// Clear all deliveries
    pub fn clear(&self) {
        self.deliveries.write().unwrap().clear();
    }

    /// Find emails sent to a specific address
    pub fn deliveries_to(&self, email: &str) -> Vec<Email> {
        self.deliveries
            .read()
            .unwrap()
            .iter()
            .filter(|e| e.to.iter().any(|t| t == email))
            .cloned()
            .collect()
    }
}

impl Default for StubMailer {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl MailerBackend for StubMailer {
    async fn send(&self, email: Email) -> Result<()> {
        tracing::debug!(
            "StubMailer: Sending email to {:?} with subject: {}",
            email.to,
            email.subject
        );
        self.deliveries.write().unwrap().push(email);
        Ok(())
    }

    async fn health_check(&self) -> Result<bool> {
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_stub_mailer() {
        let mailer = StubMailer::new();

        let email = Email::new("from@example.com", "to@example.com", "Test Subject")
            .text("Hello, World!");

        mailer.send(email).await.unwrap();

        assert_eq!(mailer.delivery_count(), 1);
        let last = mailer.last_delivery().unwrap();
        assert_eq!(last.subject, "Test Subject");
    }

    #[tokio::test]
    async fn test_stub_mailer_clear() {
        let mailer = StubMailer::new();

        let email = Email::new("from@example.com", "to@example.com", "Test");
        mailer.send(email).await.unwrap();

        assert_eq!(mailer.delivery_count(), 1);
        mailer.clear();
        assert_eq!(mailer.delivery_count(), 0);
    }

    #[tokio::test]
    async fn test_deliveries_to() {
        let mailer = StubMailer::new();

        mailer.send(Email::new("from@example.com", "alice@example.com", "To Alice")).await.unwrap();
        mailer.send(Email::new("from@example.com", "bob@example.com", "To Bob")).await.unwrap();
        mailer.send(Email::new("from@example.com", "alice@example.com", "To Alice Again")).await.unwrap();

        let alice_emails = mailer.deliveries_to("alice@example.com");
        assert_eq!(alice_emails.len(), 2);
    }
}
