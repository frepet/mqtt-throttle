use crate::{
    config::Config,
    error::AppError,
    layout::{LayoutConfig, manager::LayoutManager},
    mqtt::{
        client::{publish_error, publish_loco_status},
        topics::*,
    },
};
use rumqttc::{AsyncClient, ConnectionError, Event, Incoming};

pub async fn handle_event(
    event: Result<Event, ConnectionError>,
    client: &AsyncClient,
    layout_manager: &LayoutManager,
    config: &Config,
) -> Result<(), AppError> {
    match event {
        Ok(Event::Incoming(Incoming::Publish(msg))) => {
            handle_message(msg, client, layout_manager, config).await
        }
        Ok(Event::Incoming(Incoming::ConnAck(_))) => {
            tracing::info!("Connected to MQTT broker");
            Ok(())
        }
        Ok(_) => Ok(()),
        Err(e) => {
            tracing::error!("MQTT error: {:?}", e);
            publish_error(client, &config.throttle_id, &format!("MQTT error: {}", e)).await?;
            Err(AppError::Connection(format!(
                "MQTT connection error: {}",
                e
            )))
        }
    }
}

async fn handle_message(
    msg: rumqttc::Publish,
    client: &AsyncClient,
    layout_manager: &LayoutManager,
    config: &Config,
) -> Result<(), AppError> {
    let topic = msg.topic;
    let payload = String::from_utf8(msg.payload.to_vec())
        .map_err(|e| AppError::InvalidMessage(e.to_string()))?;

    if let Some((layout, addr, func)) = parse_command_topic(&topic) {
        handle_loco_command(layout, addr, func, payload, client, layout_manager, config).await
    } else if let Some(layout) = parse_layout_config_topic(&topic) {
        tracing::info!("Received layout config for {}: {}", layout, payload);
        layout_manager
            .add_layout(layout, LayoutConfig::parse_from_string(&payload)?)
            .await
    } else {
        tracing::warn!("Unhandled topic: {}", topic);
        Ok(())
    }
}

async fn handle_loco_command(
    layout: String,
    addr: String,
    func: String,
    payload: String,
    client: &AsyncClient,
    layout_manager: &LayoutManager,
    config: &Config,
) -> Result<(), AppError> {
    tracing::info!("Loco command: {} {} {} {}", layout, addr, func, payload);

    match layout_manager
        .send_function_command(&layout, &addr, &func, &payload)
        .await
    {
        Ok(_) => {
            publish_loco_status(client, &layout, &addr, &func, &payload).await?;
            tracing::info!("Command executed successfully");
        }
        Err(e) => {
            let error_msg = format!("Failed to execute command: {}", e);
            tracing::error!("{}", error_msg);
            publish_error(client, &config.throttle_id, &error_msg).await?;
        }
    }

    Ok(())
}

