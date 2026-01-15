use crate::error::{AuthError, Result};
use argon2::{
    password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use uuid::Uuid;

use crate::models::{AccessTokenClaims, RefreshTokenClaims};

pub struct CryptoService;

impl CryptoService {
    /// Hash a password using Argon2
    pub fn hash_password(password: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = Argon2::default();
        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| AuthError::Crypto(format!("Password hashing failed: {}", e)))?;

        Ok(password_hash.to_string())
    }

    /// Verify a password against a hash
    pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(hash)
            .map_err(|e| AuthError::Crypto(format!("Invalid hash format: {}", e)))?;

        let argon2 = Argon2::default();
        match argon2.verify_password(password.as_bytes(), &parsed_hash) {
            Ok(()) => Ok(true),
            Err(_) => Ok(false),
        }
    }

    /// Generate an access token JWT
    pub fn generate_access_token(
        user_id: Uuid,
        email: &str,
        roles: Vec<String>,
        permissions: Vec<String>,
        secret: &str,
        ttl_seconds: i64,
    ) -> Result<String> {
        let now = chrono::Utc::now().timestamp();
        let exp = now + ttl_seconds;
        let jti = Uuid::new_v4().to_string();

        let claims = AccessTokenClaims {
            sub: user_id.to_string(),
            email: email.to_string(),
            roles,
            permissions,
            exp,
            iat: now,
            jti,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_ref()),
        )
        .map_err(AuthError::Jwt)
    }

    /// Generate a refresh token JWT
    pub fn generate_refresh_token(
        user_id: Uuid,
        token_id: Uuid,
        secret: &str,
        ttl_seconds: i64,
    ) -> Result<String> {
        let now = chrono::Utc::now().timestamp();
        let exp = now + ttl_seconds;

        let claims = RefreshTokenClaims {
            sub: user_id.to_string(),
            token_id: token_id.to_string(),
            exp,
            iat: now,
        };

        encode(
            &Header::default(),
            &claims,
            &EncodingKey::from_secret(secret.as_ref()),
        )
        .map_err(AuthError::Jwt)
    }

    /// Verify and decode an access token
    pub fn verify_access_token(token: &str, secret: &str) -> Result<AccessTokenClaims> {
        let mut validation = Validation::default();
        validation.validate_exp = true;

        let token_data = decode::<AccessTokenClaims>(
            token,
            &DecodingKey::from_secret(secret.as_ref()),
            &validation,
        )
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
            _ => AuthError::InvalidToken,
        })?;

        Ok(token_data.claims)
    }

    /// Verify and decode a refresh token
    pub fn verify_refresh_token(token: &str, secret: &str) -> Result<RefreshTokenClaims> {
        let mut validation = Validation::default();
        validation.validate_exp = true;

        let token_data = decode::<RefreshTokenClaims>(
            token,
            &DecodingKey::from_secret(secret.as_ref()),
            &validation,
        )
        .map_err(|e| match e.kind() {
            jsonwebtoken::errors::ErrorKind::ExpiredSignature => AuthError::TokenExpired,
            _ => AuthError::InvalidToken,
        })?;

        Ok(token_data.claims)
    }

    /// Hash a refresh token for storage in database
    pub fn hash_refresh_token(token: &str) -> Result<String> {
        Self::hash_password(token)
    }

    /// Verify a refresh token against stored hash
    pub fn verify_refresh_token_hash(token: &str, hash: &str) -> Result<bool> {
        Self::verify_password(token, hash)
    }
}

