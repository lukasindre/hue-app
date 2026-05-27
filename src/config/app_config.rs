use config::Config;
use serde;
#[derive(serde::Deserialize, serde::Serialize)]
struct Light {
    name: String,
    id: String,
    gradient_points: u32,
}

#[derive(serde::Deserialize, serde::Serialize)]
struct LightsConfig {
    outdoor: Vec<Light>,
}

#[derive(serde::Deserialize, serde::Serialize)]
pub struct AppConfig {
    hue_username: String,
    hue_token: String,
    bridge_ip_address: String,
    lights: LightsConfig,
}

pub fn load_config() -> AppConfig {
    return Config::builder()
        .add_source(config::Environment::with_prefix("HUE").keep_prefix(true))
        .add_source(config::File::with_name("src/config/local.yaml"))
        .build()
        .unwrap()
        .try_deserialize::<AppConfig>()
        .unwrap();
}
