use chrono::{Duration, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub exp: usize,
    pub sub: String,
}

pub fn create_token(
    username: &str,
    secret: &jsonwebtoken::EncodingKey,
) -> Result<String, jsonwebtoken::errors::Error> {
    let now = Utc::now();

    let claims = Claims {
        sub: username.to_owned(),
        exp: (now + Duration::hours(1)).timestamp() as usize,
    };

    jsonwebtoken::encode(&jsonwebtoken::Header::default(), &claims, &secret)
}

pub fn validate_token(
    token: &str,
    secret: jsonwebtoken::DecodingKey,
) -> Result<Claims, jsonwebtoken::errors::Error> {
    let validation = jsonwebtoken::Validation::new(jsonwebtoken::Algorithm::HS256);
    let token_data = jsonwebtoken::decode::<Claims>(token, &secret, &validation)?;
    Ok(token_data.claims)
}
