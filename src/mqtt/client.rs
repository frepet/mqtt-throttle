use crate::{config::Config, error::AppError, mqtt::topics::*};
use rumqttc::{AsyncClient, EventLoop, LastWill, MqttOptions, QoS};
use std::time::Duration;

pub async fn connect(config: &Config) -> Result<(AsyncClient, EventLoop), AppError> {
    let mut mqttoptions = MqttOptions::new(
        &config.throttle_id,
        &config.mqtt_broker_host,
        config.mqtt_broker_port,
    );

    mqttoptions.set_last_will(LastWill::new(
        throttle_status(&config.throttle_id),
        "offline".as_bytes().to_vec(),
        QoS::AtLeastOnce,
        true,
    ));

    mqttoptions.set_keep_alive(Duration::from_secs(60));

    if let (Some(username), Some(password)) = (&config.mqtt_username, &config.mqtt_password) {
        mqttoptions.set_credentials(username, password);
    }

    let (client, eventloop) = AsyncClient::new(mqttoptions, 10);
    Ok((client, eventloop))
}

pub async fn publish_status(
    client: &AsyncClient,
    throttle_id: &str,
    status: &str,
) -> Result<(), AppError> {
    let topic = throttle_status(throttle_id);
    client
        .publish(topic.clone(), QoS::AtLeastOnce, true, status.as_bytes())
        .await?;
    Ok(())
}

pub async fn publish_error(
    client: &AsyncClient,
    throttle_id: &str,
    error: &str,
) -> Result<(), AppError> {
    let topic = throttle_errors(throttle_id);
    client
        .publish(topic, QoS::AtLeastOnce, true, error.as_bytes())
        .await?;
    Ok(())
}

pub async fn publish_loco_status(
    client: &AsyncClient,
    layout: &str,
    addr: &str,
    func: &str,
    state: &str,
) -> Result<(), AppError> {
    let topic = layout_status(layout, addr, func);
    client
        .publish(topic, QoS::AtLeastOnce, true, state.as_bytes())
        .await?;
    Ok(())
}
