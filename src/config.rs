// use color_eyre::Result;
// use serde::Deserialize;
//
// #[derive(Clone, Debug, Deserialize)]
// struct Config {
//     width: u8,
//     height: u8,
//     data: Vec<Vec<Vec<u8>>>,
// }
//
// const EMBEDDED_CONFIG: &str = include_str!("./sprites/saucer.toml");
//
// fn load_embedded_config() -> Result<Config, toml::de::Error> {
//     toml::from_str(EMBEDDED_CONFIG)
// }
//
// #[cfg(test)]
// mod tests {
//     use super::*;
//
//     #[test]
//     fn load_sprite_config_valid() -> Result<()> {
//         let config = load_embedded_config()?;
//
//         assert_eq!(2, config.width);
//         assert_eq!(2, config.height);
//         assert_eq!(2, config.data.iter().len());
//
//         Ok(())
//     }
// }
