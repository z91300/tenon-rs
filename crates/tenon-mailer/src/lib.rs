//! # tenon-mailer
//!
//! Email support for the Tenon web framework.
//!
//! Features:
//! - SMTP with proper TLS configuration
//! - Stub mailer for testing
//! - Email templates (planned)

mod stub;

#[cfg(feature = "smtp")]
mod smtp;

pub use stub::StubMailer;

#[cfg(feature = "smtp")]
pub use smtp::SmtpMailer;

// Re-export the MailerBackend trait and Email type
pub use tenon_core::traits::{Attachment, Email, MailerBackend};
pub use tenon_core::error::{AppError, Result};

use std::sync::Arc;
use tenon_config::MailerConfig;

/// Create a mailer instance from configuration
pub fn create_mailer(config: &MailerConfig) -> Result<Arc<dyn MailerBackend>> {
    if config.stub {
        return Ok(Arc::new(StubMailer::new()));
    }

    #[cfg(feature = "smtp")]
    {
        let smtp_config = config.smtp.as_ref()
            .ok_or_else(|| AppError::config("SMTP config required when stub is false"))?;
        let mailer = SmtpMailer::new(smtp_config, &config.from)?;
        Ok(Arc::new(mailer))
    }

    #[cfg(not(feature = "smtp"))]
    {
        Err(AppError::config("SMTP feature not enabled"))
    }
}
