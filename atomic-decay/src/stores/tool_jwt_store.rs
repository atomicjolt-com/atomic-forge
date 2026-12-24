use async_trait::async_trait;
use atomic_lti::errors::SecureError;
use atomic_lti::id_token::IdToken;
use atomic_lti::jwt::encode_using_store;
use atomic_lti::stores::jwt_store::JwtStore;
use atomic_lti::stores::key_store::KeyStore;
use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

#[derive(Debug, Deserialize, Serialize, Clone)]
pub struct ToolJwt {
  pub client_id: String,
  pub deployment_id: String,
  pub iss: String,
  pub sub: String,
  pub exp: i64,
  pub iat: i64,
  pub names_and_roles_endpoint_url: Option<String>,
  pub platform_iss: String,
  pub deep_link_claim_data: Option<String>,
  // Set only when the platform shares them. Tokens issued before these fields
  // existed still decode.
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub email: Option<String>,
  #[serde(default, skip_serializing_if = "Option::is_none")]
  pub name: Option<String>,
  #[serde(default, skip_serializing_if = "Vec::is_empty")]
  pub roles: Vec<String>,
}

pub struct ToolJwtStore {
  pub key_store: Arc<dyn KeyStore + Send + Sync>,
  pub host: String,
}

// A factory struct that can create AsyncToolJwtStore instances with the correct host
#[allow(dead_code)] // Public API - may be used by external consumers
pub struct AsyncToolJwtStoreFactory {
  pub key_store: Arc<dyn KeyStore + Send + Sync>,
}

impl AsyncToolJwtStoreFactory {
  #[allow(dead_code)] // Public API - may be used by external consumers
  pub fn create_with_host(&self, host: String) -> ToolJwtStore {
    ToolJwtStore {
      key_store: Arc::clone(&self.key_store),
      host,
    }
  }
}

#[async_trait]
impl JwtStore for ToolJwtStore {
  async fn build_jwt(&self, id_token: &IdToken) -> Result<String, SecureError> {
    let names_and_roles_endpoint_url = id_token
      .names_and_roles
      .as_ref()
      .map(|names_and_roles| names_and_roles.context_memberships_url.clone());

    let jwt = ToolJwt {
      client_id: id_token.client_id(),
      deployment_id: id_token.deployment_id.clone(),
      iss: self.host.clone(),
      platform_iss: id_token.iss.clone(),
      sub: id_token.sub.clone(), // sub provides the LMS user id
      iat: Utc::now().timestamp(),
      exp: (Utc::now() + Duration::minutes(300)).timestamp(),
      names_and_roles_endpoint_url,
      deep_link_claim_data: id_token.data.clone(),
      email: id_token.email.clone(),
      name: id_token.name.clone(),
      roles: id_token.roles.clone(),
    };

    encode_using_store(&jwt, &*self.key_store).await
  }
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::tests::helpers::test_helpers::create_test_id_token;
  use atomic_lti::jwt::decode_using_store;
  use atomic_lti::stores::key_store::KeyStore;
  use openssl::rsa::Rsa;
  use std::collections::HashMap;

  struct MockKeyStore {
    keys: HashMap<String, Rsa<openssl::pkey::Private>>,
    current_kid: String,
  }

  #[async_trait]
  impl KeyStore for MockKeyStore {
    async fn get_current_keys(
      &self,
      _limit: i64,
    ) -> Result<HashMap<String, Rsa<openssl::pkey::Private>>, SecureError> {
      Ok(self.keys.clone())
    }

    async fn get_current_key(&self) -> Result<(String, Rsa<openssl::pkey::Private>), SecureError> {
      self
        .keys
        .get(&self.current_kid)
        .map(|key| (self.current_kid.clone(), key.clone()))
        .ok_or(SecureError::EmptyKeys)
    }

    async fn get_key(&self, kid: &str) -> Result<Rsa<openssl::pkey::Private>, SecureError> {
      self.keys.get(kid).cloned().ok_or(SecureError::InvalidKeyId)
    }
  }

  async fn test_decode_tool_jwt(
    tool_jwt: &str,
    key_store: &dyn KeyStore,
  ) -> Result<ToolJwt, SecureError> {
    let data = decode_using_store::<ToolJwt>(tool_jwt, key_store).await?;
    Ok(data.claims)
  }

  #[tokio::test]
  async fn test_encode_decode() {
    let tool_jwt = ToolJwt {
      client_id: "test_client_id".to_string(),
      iss: "test_iss".to_string(),
      deployment_id: "test_deployment_id".to_string(),
      platform_iss: "test_platform_iss".to_string(),
      sub: "bob".to_string(),
      iat: Utc::now().timestamp(),
      exp: (Utc::now() + Duration::minutes(300)).timestamp(),
      names_and_roles_endpoint_url: None,
      deep_link_claim_data: None,
      email: None,
      name: None,
      roles: vec![],
    };

    // Generate a fresh RSA key for testing
    let rsa_key = openssl::rsa::Rsa::generate(2048).unwrap();

    let mut keys = HashMap::new();
    let kid = "test_key_1";
    keys.insert(kid.to_string(), rsa_key);

    let key_store = MockKeyStore {
      keys,
      current_kid: kid.to_string(),
    };

    // Test encoding
    let encoded_jwt = encode_using_store(&tool_jwt, &key_store)
      .await
      .expect("Failed to encode JWT");
    assert!(!encoded_jwt.is_empty());

    // Test decoding
    let decoded_jwt = test_decode_tool_jwt(&encoded_jwt, &key_store)
      .await
      .unwrap();
    assert_eq!(decoded_jwt.iss, tool_jwt.iss);
  }

  #[tokio::test]
  async fn test_build_jwt_carries_user_details() {
    let kid = "test_key_1".to_string();
    let key_store = Arc::new(MockKeyStore {
      keys: HashMap::from([(kid.clone(), Rsa::generate(2048).unwrap())]),
      current_kid: kid,
    });
    let store = ToolJwtStore {
      key_store: key_store.clone(),
      host: "https://tool.example.com".to_string(),
    };

    let mut id_token = create_test_id_token("https://lms.example.com", "client-1", "user-1");
    id_token.email = Some("ada@example.com".to_string());
    id_token.name = Some("Ada".to_string());
    id_token.roles = vec!["Learner".to_string()];

    let jwt = store.build_jwt(&id_token).await.unwrap();
    let claims = test_decode_tool_jwt(&jwt, &*key_store).await.unwrap();
    assert_eq!(claims.email.as_deref(), Some("ada@example.com"));
    assert_eq!(claims.name.as_deref(), Some("Ada"));
    assert_eq!(claims.roles, vec!["Learner".to_string()]);
  }

  #[test]
  fn test_token_without_user_details_still_decodes() {
    let claims: ToolJwt = serde_json::from_value(serde_json::json!({
      "client_id": "c", "deployment_id": "d", "iss": "i", "sub": "s", "exp": 1, "iat": 1,
      "names_and_roles_endpoint_url": null, "platform_iss": "p", "deep_link_claim_data": null
    }))
    .unwrap();
    assert_eq!(claims.email, None);
    assert_eq!(claims.name, None);
    assert!(claims.roles.is_empty());
  }

  #[tokio::test]
  async fn test_decode_with_wrong_kid() {
    let tool_jwt = ToolJwt {
      client_id: "test_client_id".to_string(),
      sub: "bob".to_string(),
      iss: "test_iss".to_string(),
      deployment_id: "test_deployment_id".to_string(),
      platform_iss: "test_platform_iss".to_string(),
      iat: Utc::now().timestamp(),
      exp: (Utc::now() + Duration::minutes(300)).timestamp(),
      names_and_roles_endpoint_url: None,
      deep_link_claim_data: None,
      email: None,
      name: None,
      roles: vec![],
    };

    // Generate fresh RSA keys for testing
    let rsa_key1 = openssl::rsa::Rsa::generate(2048).unwrap();

    let mut keys1 = HashMap::new();
    let kid1 = "test_key_1";
    keys1.insert(kid1.to_string(), rsa_key1);

    let key_store = MockKeyStore {
      keys: keys1,
      current_kid: kid1.to_string(),
    };

    // Encode
    let encoded_jwt = encode_using_store(&tool_jwt, &key_store)
      .await
      .expect("Failed to encode JWT");

    // Decode with a different key store
    let rsa_key2 = openssl::rsa::Rsa::generate(2048).unwrap();

    let mut keys2 = HashMap::new();
    let kid2 = "test_key_2";
    keys2.insert(kid2.to_string(), rsa_key2);

    let key_store_too = MockKeyStore {
      keys: keys2,
      current_kid: kid2.to_string(),
    };

    let result = test_decode_tool_jwt(&encoded_jwt, &key_store_too).await;

    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), SecureError::InvalidKeyId);
  }
}
