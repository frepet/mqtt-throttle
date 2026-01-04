use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("MQTT error: {0}")]
    Mqtt(#[from] rumqttc::ClientError),
    
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    
    #[error("Invalid topic format: {0}")]
    InvalidTopic(String),
    
    #[error("Invalid message format: {0}")]
    InvalidMessage(String),
    
    #[error("Connection error: {0}")]
    Connection(String),
    
    #[error("Layout '{0}' not found")]
    LayoutNotFound(String),
    
    #[error("Configuration error: {0}")]
    Config(#[from] anyhow::Error),
}