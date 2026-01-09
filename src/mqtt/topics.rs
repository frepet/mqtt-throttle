pub fn throttle_status(throttle_id: &str) -> String {
    format!("throttle/{}/status", throttle_id)
}

pub fn throttle_errors(throttle_id: &str) -> String {
    format!("throttle/{}/errors", throttle_id)
}

pub fn layout_config(layout: &str) -> String {
    format!("layout/{}/config/tcp", layout)
}

pub fn layout_command(layout: &str) -> String {
    format!("layout/+/cmd/loco/+/f/+")
}

pub fn layout_status(layout: &str, addr: &str, func: &str) -> String {
    format!("layout/{}/status/loco/{}/f/{}", layout, addr, func)
}

pub fn parse_command_topic(topic: &str) -> Option<(String, String, String)> {
    let parts: Vec<&str> = topic.split('/').collect();
    if parts.len() == 7
        && parts[0] == "layout"
        && parts[2] == "cmd"
        && parts[3] == "loco"
        && parts[5] == "f"
    {
        Some((
            parts[1].to_string(), // layout
            parts[4].to_string(), // addr
            parts[6].to_string(), // func
        ))
    } else {
        None
    }
}

pub fn parse_layout_config_topic(topic: &str) -> Option<String> {
    let parts: Vec<&str> = topic.split('/').collect();
    if parts.len() == 4 && parts[0] == "layout" && parts[2] == "config" && parts[3] == "tcp" {
        Some(parts[1].to_string()) // layout
    } else {
        None
    }
}
