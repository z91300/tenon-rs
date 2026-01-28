//! Mailer backend trait

use crate::error::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

/// Email attachment
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Attachment {
    /// Filename
    pub filename: String,
    /// Content type (MIME type)
    pub content_type: String,
    /// File content
    pub content: Vec<u8>,
}

/// Email delivery data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Email {
    /// Sender address
    pub from: String,
    /// Recipient addresses
    pub to: Vec<String>,
    /// CC addresses
    pub cc: Vec<String>,
    /// BCC addresses
    pub bcc: Vec<String>,
    /// Reply-to address
    pub reply_to: Option<String>,
    /// Email subject
    pub subject: String,
    /// Plain text body
    pub text_body: Option<String>,
    /// HTML body
    pub html_body: Option<String>,
    /// Attachments
    pub attachments: Vec<Attachment>,
}

impl Email {
    /// Create a new email
    pub fn new(from: impl Into<String>, to: impl Into<String>, subject: impl Into<String>) -> Self {
        Self {
            from: from.into(),
            to: vec![to.into()],
            cc: vec![],
            bcc: vec![],
            reply_to: None,
            subject: subject.into(),
            text_body: None,
            html_body: None,
            attachments: vec![],
        }
    }

    /// Add a recipient
    pub fn to(mut self, to: impl Into<String>) -> Self {
        self.to.push(to.into());
        self
    }

    /// Add a CC recipient
    pub fn cc(mut self, cc: impl Into<String>) -> Self {
        self.cc.push(cc.into());
        self
    }

    /// Add a BCC recipient
    pub fn bcc(mut self, bcc: impl Into<String>) -> Self {
        self.bcc.push(bcc.into());
        self
    }

    /// Set the reply-to address
    pub fn reply_to(mut self, reply_to: impl Into<String>) -> Self {
        self.reply_to = Some(reply_to.into());
        self
    }

    /// Set the plain text body
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text_body = Some(text.into());
        self
    }

    /// Set the HTML body
    pub fn html(mut self, html: impl Into<String>) -> Self {
        self.html_body = Some(html.into());
        self
    }

    /// Add an attachment
    pub fn attach(mut self, attachment: Attachment) -> Self {
        self.attachments.push(attachment);
        self
    }
}

/// Mailer backend trait for pluggable mailer implementations
#[async_trait]
pub trait MailerBackend: Send + Sync {
    /// Send an email
    async fn send(&self, email: Email) -> Result<()>;

    /// Check if the mailer is healthy
    async fn health_check(&self) -> Result<bool> {
        Ok(true)
    }
}
