mod config;
mod error;
mod logging;
mod mqtt;
mod dccex;
mod layout;

use anyhow::Result;
use rumqttc::QoS;

#[tokio::main]
async fn main() -> Result<()> {
    logging::init();
    let config = config::env::Config::load()?;
    let (mqtt_client, mut event_loop) = mqtt::client::connect(&config).await?;
    
    // Publish online status
    mqtt::client::publish_status(&mqtt_client, &config.throttle_id, "online").await?;
    
    // Subscribe to command topics
    mqtt_client.subscribe("layout/+/cmd/loco/+/f/+", QoS::AtLeastOnce).await?;
    
    // Discover layouts and establish connections
    let layout_manager = layout::manager::LayoutManager::initialize(&mqtt_client).await?;
    
    // Main loop - just function calls
    loop {
        tokio::select! {
            event = event_loop.poll() => {
                mqtt::handlers::handle_event(event, &mqtt_client, &layout_manager, &config).await?;
            }
        }
    }
}
