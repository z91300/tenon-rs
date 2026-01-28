//! SMTP mailer with proper TLS configuration

use async_trait::async_trait;
use lettre::{
    message::{header::ContentType, MultiPart, SinglePart},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use tenon_config::SmtpConfig;
use tenon_core::error::{AppError, Result};
use tenon_core::traits::{Email, MailerBackend};

/// SMTP mailer with secure configuration
pub struct SmtpMailer {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    #[allow(dead_code)]
    default_from: String,
}

impl SmtpMailer {
    /// Create a new SMTP mailer with proper TLS
    pub fn new(config: &SmtpConfig, default_from: &str) -> Result<Self> {
        let builder = if config.secure {
            // Use implicit TLS (port 465)
            AsyncSmtpTransport::<Tokio1Executor>::relay(&config.host)
                .map_err(|e| AppError::config(format!("Invalid SMTP host: {}", e)))?
        } else if config.starttls {
            // Use STARTTLS (port 587)
            AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(&config.host)
                .map_err(|e| AppError::config(format!("Invalid SMTP host: {}", e)))?
        } else {
            // Unencrypted (NOT RECOMMENDED for production)
            tracing::warn!("Using unencrypted SMTP connection - not recommended for production!");
            AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(&config.host)
        };

        let mut builder = builder.port(config.port);

        // Add authentication if credentials provided
        if let (Some(user), Some(password)) = (&config.user, &config.password) {
            let creds = Credentials::new(user.clone(), password.clone());
            builder = builder.credentials(creds);
        }

        let transport = builder.build();

        Ok(Self {
            transport,
            default_from: default_from.to_string(),
        })
    }

    /// Build a lettre Message from our Email type
    fn build_message(&self, email: &Email) -> Result<Message> {
        let from = email.from.parse()
            .map_err(|e| AppError::Mailer(format!("Invalid from address: {}", e)))?;

        let mut builder = Message::builder()
            .from(from)
            .subject(&email.subject);

        // Add recipients
        for to in &email.to {
            builder = builder.to(to.parse()
                .map_err(|e| AppError::Mailer(format!("Invalid to address: {}", e)))?);
        }

        // Add CC
        for cc in &email.cc {
            builder = builder.cc(cc.parse()
                .map_err(|e| AppError::Mailer(format!("Invalid CC address: {}", e)))?);
        }

        // Add BCC
        for bcc in &email.bcc {
            builder = builder.bcc(bcc.parse()
                .map_err(|e| AppError::Mailer(format!("Invalid BCC address: {}", e)))?);
        }

        // Add Reply-To
        if let Some(ref reply_to) = email.reply_to {
            builder = builder.reply_to(reply_to.parse()
                .map_err(|e| AppError::Mailer(format!("Invalid reply-to address: {}", e)))?);
        }

        // Build body
        let message = match (&email.html_body, &email.text_body) {
            (Some(html), Some(text)) => {
                // Multipart alternative (text + HTML)
                builder
                    .multipart(
                        MultiPart::alternative()
                            .singlepart(
                                SinglePart::builder()
                                    .header(ContentType::TEXT_PLAIN)
                                    .body(text.clone()),
                            )
                            .singlepart(
                                SinglePart::builder()
                                    .header(ContentType::TEXT_HTML)
                                    .body(html.clone()),
                            ),
                    )
                    .map_err(|e| AppError::Mailer(format!("Failed to build message: {}", e)))?
            }
            (Some(html), None) => {
                builder
                    .header(ContentType::TEXT_HTML)
                    .body(html.clone())
                    .map_err(|e| AppError::Mailer(format!("Failed to build message: {}", e)))?
            }
            (None, Some(text)) => {
                builder
                    .header(ContentType::TEXT_PLAIN)
                    .body(text.clone())
                    .map_err(|e| AppError::Mailer(format!("Failed to build message: {}", e)))?
            }
            (None, None) => {
                builder
                    .body(String::new())
                    .map_err(|e| AppError::Mailer(format!("Failed to build message: {}", e)))?
            }
        };

        Ok(message)
    }
}

#[async_trait]
impl MailerBackend for SmtpMailer {
    async fn send(&self, email: Email) -> Result<()> {
        let message = self.build_message(&email)?;

        self.transport
            .send(message)
            .await
            .map_err(|e| AppError::Mailer(format!("Failed to send email: {}", e)))?;

        tracing::info!(
            "Email sent to {:?} with subject: {}",
            email.to,
            email.subject
        );

        Ok(())
    }

    async fn health_check(&self) -> Result<bool> {
        self.transport
            .test_connection()
            .await
            .map_err(|e| AppError::Mailer(format!("SMTP health check failed: {}", e)))
    }
}
