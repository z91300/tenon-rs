//! Configuration validation

use crate::Config;
use tenon_core::error::{AppError, Result};

/// Validation error details
#[derive(Debug, Clone)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl std::fmt::Display for ValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}: {}", self.field, self.message)
    }
}

/// Configuration validator
pub struct ConfigValidator;

impl ConfigValidator {
    /// Validate the configuration
    pub fn validate(config: &Config) -> Result<()> {
        let mut errors = Vec::new();

        // Server validation
        if config.server.port == 0 {
            errors.push(ValidationError {
                field: "server.port".into(),
                message: "port must be greater than 0".into(),
            });
        }

        if config.server.host.is_empty() {
            errors.push(ValidationError {
                field: "server.host".into(),
                message: "host cannot be empty".into(),
            });
        }

        // Database validation
        if config.database.url.is_empty() {
            errors.push(ValidationError {
                field: "database.url".into(),
                message: "database URL cannot be empty".into(),
            });
        }

        if config.database.max_connections == 0 {
            errors.push(ValidationError {
                field: "database.max_connections".into(),
                message: "max_connections must be greater than 0".into(),
            });
        }

        if config.database.min_connections > config.database.max_connections {
            errors.push(ValidationError {
                field: "database.min_connections".into(),
                message: "min_connections cannot exceed max_connections".into(),
            });
        }

        // Auth validation
        if let Some(ref auth) = config.auth {
            if let Some(ref jwt) = auth.jwt {
                if jwt.secret.is_empty() && config.is_prod() {
                    errors.push(ValidationError {
                        field: "auth.jwt.secret".into(),
                        message: "JWT secret cannot be empty in production".into(),
                    });
                }
                if jwt.secret.len() < 32 && !jwt.secret.is_empty() {
                    errors.push(ValidationError {
                        field: "auth.jwt.secret".into(),
                        message: "JWT secret should be at least 32 characters".into(),
                    });
                }
            }
            if let Some(ref session) = auth.session {
                if session.secret.is_empty() && config.is_prod() {
                    errors.push(ValidationError {
                        field: "auth.session.secret".into(),
                        message: "Session secret cannot be empty in production".into(),
                    });
                }
            }
        }

        // Mailer validation
        if let Some(ref mailer) = config.mailer {
            if mailer.from.is_empty() {
                errors.push(ValidationError {
                    field: "mailer.from".into(),
                    message: "mailer 'from' address cannot be empty".into(),
                });
            }
            if !mailer.stub {
                if mailer.smtp.is_none() {
                    errors.push(ValidationError {
                        field: "mailer.smtp".into(),
                        message: "SMTP config required when stub mode is disabled".into(),
                    });
                }
            }
        }

        // Storage validation
        if let Some(ref storage) = config.storage {
            match storage.backend.as_str() {
                "local" => {
                    if storage.path.is_none() {
                        errors.push(ValidationError {
                            field: "storage.path".into(),
                            message: "path is required for local storage".into(),
                        });
                    }
                }
                "s3" => {
                    if storage.bucket.is_none() {
                        errors.push(ValidationError {
                            field: "storage.bucket".into(),
                            message: "bucket is required for S3 storage".into(),
                        });
                    }
                }
                _ => {}
            }
        }

        // Workers validation
        if config.workers.concurrency == 0 {
            errors.push(ValidationError {
                field: "workers.concurrency".into(),
                message: "worker concurrency must be greater than 0".into(),
            });
        }

        // Return errors if any
        if !errors.is_empty() {
            let error_messages: Vec<String> = errors.iter().map(|e| e.to_string()).collect();
            return Err(AppError::config(format!(
                "Configuration validation failed:\n  - {}",
                error_messages.join("\n  - ")
            )));
        }

        Ok(())
    }

    /// Parse size string (e.g., "2mb", "1gb") to bytes
    pub fn parse_size(size: &str) -> Result<usize> {
        let size = size.trim().to_lowercase();
        
        let (num_str, multiplier) = if size.ends_with("gb") {
            (&size[..size.len() - 2], 1024 * 1024 * 1024)
        } else if size.ends_with("mb") {
            (&size[..size.len() - 2], 1024 * 1024)
        } else if size.ends_with("kb") {
            (&size[..size.len() - 2], 1024)
        } else if size.ends_with('b') {
            (&size[..size.len() - 1], 1)
        } else {
            // Assume bytes if no suffix
            (size.as_str(), 1)
        };

        let num: usize = num_str.trim().parse()
            .map_err(|_| AppError::config(format!("Invalid size format: {}", size)))?;
        
        Ok(num * multiplier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_config() {
        let config = Config::default();
        assert!(ConfigValidator::validate(&config).is_ok());
    }

    #[test]
    fn test_invalid_port() {
        let mut config = Config::default();
        config.server.port = 0;
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("port"));
    }

    #[test]
    fn test_invalid_connections() {
        let mut config = Config::default();
        config.database.min_connections = 100;
        config.database.max_connections = 10;
        let result = ConfigValidator::validate(&config);
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("min_connections"));
    }

    #[test]
    fn test_parse_size() {
        assert_eq!(ConfigValidator::parse_size("1024").unwrap(), 1024);
        assert_eq!(ConfigValidator::parse_size("1kb").unwrap(), 1024);
        assert_eq!(ConfigValidator::parse_size("1KB").unwrap(), 1024);
        assert_eq!(ConfigValidator::parse_size("2mb").unwrap(), 2 * 1024 * 1024);
        assert_eq!(ConfigValidator::parse_size("1gb").unwrap(), 1024 * 1024 * 1024);
        assert_eq!(ConfigValidator::parse_size("500b").unwrap(), 500);
    }

    #[test]
    fn test_parse_size_invalid() {
        assert!(ConfigValidator::parse_size("invalid").is_err());
        assert!(ConfigValidator::parse_size("abc mb").is_err());
    }
}
