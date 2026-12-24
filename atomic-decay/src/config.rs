use ::config::File;
use lazy_static::lazy_static;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Clone)]
pub struct Config {
  pub host: String,
  pub port: i32,
  pub database_url: String,
  pub jwk_passphrase: String,
  #[serde(default = "default_allowed_origins")]
  pub allowed_origins: Vec<String>,
}

fn default_allowed_origins() -> Vec<String> {
  vec!["http://localhost:3000".to_string()]
}

impl Config {
  pub fn from_env() -> Result<Self, ::config::ConfigError> {
    let cfg = ::config::Config::builder()
      .add_source(::config::Environment::default().try_parsing(true))
      .add_source(File::from(Path::new("config/secrets.json")))
      .build()?;

    cfg.try_deserialize()
  }
}

// Throw the Config struct into a CONFIG lazy_static to avoid multiple processing
lazy_static! {
  pub static ref CONFIG: Config = Config::from_env().unwrap();
}

#[cfg(test)]
mod tests {
  use super::*;

  // The app reads these from the environment at startup. Only fill in values
  // that are missing, so other tests keep the real DATABASE_URL.
  fn set_test_env() {
    for (key, value) in [
      ("HOST", "127.0.0.1"),
      ("PORT", "8080"),
      ("DATABASE_URL", "postgres://localhost/unused_by_config_tests"),
      ("JWK_PASSPHRASE", "test_passphrase"),
    ] {
      if std::env::var(key).is_err() {
        std::env::set_var(key, value);
      }
    }
  }

  #[test]
  fn it_gets_a_config() {
    set_test_env();
    let cfg = Config::from_env().expect("config should load from env and config/secrets.json");
    assert_ne!(cfg.host, "".to_string());
    assert_ne!(cfg.jwk_passphrase, "".to_string());
  }

  #[test]
  fn it_gets_a_config_from_the_lazy_static() {
    set_test_env();
    let config = &CONFIG;
    assert_ne!(config.host, "".to_string());
  }
}
