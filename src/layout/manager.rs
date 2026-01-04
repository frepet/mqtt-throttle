use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use rumqttc::{AsyncClient, QoS};
use crate::{error::AppError, mqtt::topics::layout_config, layout::config::LayoutConfig, dccex::connection::DccExConnection};

pub struct LayoutManager {
    connections: Arc<Mutex<HashMap<String, DccExConnection>>>,
}

impl LayoutManager {
    pub fn new() -> Self {
        LayoutManager {
            connections: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    pub async fn initialize(client: &AsyncClient) -> Result<Self, AppError> {
        let manager = Self::new();
        
        // Subscribe to layout config topics
        client
            .subscribe("layout/+/config/tcp", QoS::AtLeastOnce)
            .await?;
        
        tracing::info!("Layout manager initialized");
        Ok(manager)
    }

    pub async fn discover_layouts(
        &self,
        client: &AsyncClient,
    ) -> Result<(), AppError> {
        // In a real implementation, we would query retained messages
        // For now, this is a placeholder that would be enhanced
        // to handle discovery of layout configurations
        tracing::info!("Layout discovery started");
        Ok(())
    }

    pub async fn add_layout(
        &self,
        layout_name: String,
        config: LayoutConfig,
    ) -> Result<(), AppError> {
        let mut connection = DccExConnection::connect(&config.host, config.port).await?;
        
        // Test connection with ping
        connection.ping().await?;
        
        let mut connections = self.connections.lock().await;
        connections.insert(layout_name.clone(), connection);
        
        tracing::info!("Added layout: {} -> {}:{}", layout_name, config.host, config.port);
        Ok(())
    }

    pub async fn send_function_command(
        &self,
        layout: &str,
        addr: &str,
        func: &str,
        state: &str,
    ) -> Result<(), AppError> {
        let mut connections = self.connections.lock().await;
        
        if let Some(connection) = connections.get_mut(layout) {
            connection.send_function_command(addr, func, state).await?;
            tracing::debug!("Command sent to layout {}: F {} {} {}", layout, addr, func, state);
        } else {
            return Err(AppError::LayoutNotFound(layout.to_string()));
        }
        
        Ok(())
    }

    pub async fn has_layout(&self, layout: &str) -> bool {
        let connections = self.connections.lock().await;
        connections.contains_key(layout)
    }
}