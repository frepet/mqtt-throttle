#[derive(Debug, Clone)]
pub struct LayoutConfig {
    pub host: String,
    pub port: u16,
}

impl LayoutConfig {
    pub fn parse_from_string(config_str: &str) -> Result<Self, crate::error::AppError> {
        let parts: Vec<&str> = config_str.trim().split(':').collect();
        if parts.len() != 2 {
            return Err(crate::error::AppError::InvalidTopic(format!(
                "Invalid layout config format: {}", config_str
            )));
        }

        let host = parts[0].to_string();
        let port = parts[1]
            .parse()
            .map_err(|e| crate::error::AppError::InvalidMessage(format!("Invalid port: {}", e)))?;

        Ok(LayoutConfig { host, port })
    }
}