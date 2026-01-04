use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub mqtt_broker_host: String,
    pub mqtt_broker_port: u16,
    pub mqtt_username: Option<String>,
    pub mqtt_password: Option<String>,
    pub throttle_id: String,
    pub log_level: String,
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        dotenvy::dotenv().ok();

        let mqtt_broker_host = env::var("MQTT_BROKER_HOST")
            .unwrap_or_else(|_| "localhost".to_string());
        let mqtt_broker_port = env::var("MQTT_BROKER_PORT")
            .unwrap_or_else(|_| "1883".to_string())
            .parse()?;
        let mqtt_username = env::var("MQTT_USERNAME").ok();
        let mqtt_password = env::var("MQTT_PASSWORD").ok();
        let throttle_id = env::var("THROTTLE_ID")
            .map_err(|_| anyhow::anyhow!("THROTTLE_ID environment variable is required"))?;
        let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_string());

        Ok(Config {
            mqtt_broker_host,
            mqtt_broker_port,
            mqtt_username,
            mqtt_password,
            throttle_id,
            log_level,
        })
    }
}