use reqwest::Client;
use serde::Deserialize;
use thiserror::Error;

const BASE_URL: &str = "https://api.infrai.cc";

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("missing INFRAI_API_KEY")]
    MissingKey,
    #[error("usage: media-ab-router <existing-user-id> [flag-key]")]
    MissingUserId,
    #[error("transport: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("infrai rejected request: {0}")]
    Infrai(String),
    #[error("invalid response: {0}")]
    Decode(#[from] serde_json::Error),
}

#[derive(Debug, Deserialize)]
struct Envelope<T> { ok: bool, data: Option<T>, error: Option<ApiError> }

#[derive(Debug, Deserialize)]
struct ApiError { code: Option<String>, message: Option<String> }

#[derive(Debug, Deserialize)]
struct FlagValue { value: serde_json::Value }

#[derive(Debug, Deserialize)]
struct User { user_id: String, email: Option<String> }

pub struct InfraiClient { http: Client, key: String }

impl InfraiClient {
    pub fn from_env() -> Result<Self, ServiceError> {
        let key = std::env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingKey)?;
        Ok(Self { http: Client::new(), key })
    }

    async fn get<T: for<'de> Deserialize<'de>>(&self, path: &str) -> Result<T, ServiceError> {
        let response = self.http.get(format!("{BASE_URL}{path}"))
            .header("Authorization", format!("Bearer {}", self.key))
            .send().await?;
        let envelope: Envelope<T> = response.json().await?;
        if !envelope.ok {
            let err = envelope.error.unwrap_or(ApiError { code: None, message: None });
            return Err(ServiceError::Infrai(format!("{}: {}", err.code.unwrap_or_default(), err.message.unwrap_or_default())));
        }
        envelope.data.ok_or_else(|| ServiceError::Infrai("empty data".into()))
    }

    pub async fn bucket(&self, key: &str) -> Result<String, ServiceError> {
        // canonical capability: flags.get_value
        let value: FlagValue = self.get(&format!("/v1/flags/get_value/{key}")).await?;
        Ok(value.value.as_str().unwrap_or("control").to_owned())
    }

    pub async fn user(&self, user_id: &str) -> Result<User, ServiceError> {
        self.get(&format!("/v1/auth/user/get/{user_id}")).await
    }
}

#[derive(Debug, PartialEq)]
pub enum Delivery { Control, Variant }

pub fn delivery_for(bucket: &str) -> Delivery {
    if bucket == "variant" { Delivery::Variant } else { Delivery::Control }
}

pub async fn route(client: &InfraiClient, user_id: &str, flag: &str) -> Result<(String, Delivery), ServiceError> {
    let user = client.user(user_id).await?;
    let bucket = client.bucket(flag).await?;
    Ok((user.user_id, delivery_for(&bucket)))
}

#[tokio::main]
async fn main() -> Result<(), ServiceError> {
    let mut args = std::env::args().skip(1);
    let user_id = args.next().filter(|id| !id.trim().is_empty())
        .ok_or(ServiceError::MissingUserId)?;
    let flag = args.next().unwrap_or_else(|| "media-streaming-ab".into());
    let client = InfraiClient::from_env()?;
    let (resolved_user, delivery) = route(&client, &user_id, &flag).await?;
    println!("user={resolved_user} delivery={delivery:?}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decodes_auth_user_contract() {
        let envelope: Envelope<User> = serde_json::from_str(
            r#"{"ok":true,"data":{"user_id":"test-user"}}"#,
        ).unwrap();
        assert_eq!(envelope.data.unwrap().user_id, "test-user");
    }

    #[test]
    fn stable_business_decision() {
        assert_eq!(delivery_for("variant"), Delivery::Variant);
        assert_eq!(delivery_for("control"), Delivery::Control);
        assert_eq!(delivery_for("unexpected"), Delivery::Control);
    }
}
