use crate::error::{AuthError, Result};
use crate::models::RefreshToken;
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub struct TokenRepository;

impl TokenRepository {
    /// Create a new refresh token record
    pub async fn create_refresh_token(
        pool: &PgPool,
        token_id: Uuid,
        user_id: Uuid,
        token_hash: &str,
        expires_at: chrono::DateTime<Utc>,
    ) -> Result<()> {
        sqlx::query(
            "INSERT INTO refresh_tokens (id, user_id, token_hash, expires_at, revoked, created_at)
             VALUES ($1, $2, $3, $4, false, $5)",
        )
        .bind(token_id)
        .bind(user_id)
        .bind(token_hash)
        .bind(expires_at)
        .bind(Utc::now())
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(())
    }

    /// Find refresh token by ID
    pub async fn find_refresh_token_by_id(
        pool: &PgPool,
        token_id: Uuid,
    ) -> Result<Option<RefreshToken>> {
        let token = sqlx::query_as::<_, RefreshToken>(
            "SELECT id, user_id, token_hash, expires_at, revoked, revoked_at, created_at
             FROM refresh_tokens
             WHERE id = $1",
        )
        .bind(token_id)
        .fetch_optional(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(token)
    }

    /// Revoke a refresh token
    pub async fn revoke_refresh_token(pool: &PgPool, token_id: Uuid) -> Result<()> {
        sqlx::query(
            "UPDATE refresh_tokens
             SET revoked = true, revoked_at = $1
             WHERE id = $2",
        )
        .bind(Utc::now())
        .bind(token_id)
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(())
    }

    /// Revoke all refresh tokens for a user
    pub async fn revoke_all_user_tokens(pool: &PgPool, user_id: Uuid) -> Result<()> {
        sqlx::query(
            "UPDATE refresh_tokens
             SET revoked = true, revoked_at = $1
             WHERE user_id = $2 AND revoked = false",
        )
        .bind(Utc::now())
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(())
    }

    /// Add token to revocation list (for access tokens)
    pub async fn revoke_access_token(
        pool: &PgPool,
        jti: &str,
        expires_at: chrono::DateTime<Utc>,
    ) -> Result<()> {
        let id = Uuid::new_v4();

        sqlx::query(
            "INSERT INTO revoked_tokens (id, jti, expires_at, revoked_at)
             VALUES ($1, $2, $3, $4)
             ON CONFLICT (jti) DO NOTHING",
        )
        .bind(id)
        .bind(jti)
        .bind(expires_at)
        .bind(Utc::now())
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(())
    }

    /// Check if access token is revoked
    pub async fn is_access_token_revoked(pool: &PgPool, jti: &str) -> Result<bool> {
        let result = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM revoked_tokens WHERE jti = $1)",
        )
        .bind(jti)
        .fetch_one(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(result)
    }

    /// Clean up expired tokens (should be run periodically)
    pub async fn cleanup_expired_tokens(pool: &PgPool) -> Result<u64> {
        let deleted = sqlx::query(
            "DELETE FROM refresh_tokens WHERE expires_at < $1",
        )
        .bind(Utc::now())
        .execute(pool)
        .await
        .map_err(AuthError::Database)?
        .rows_affected();

        let _ = sqlx::query(
            "DELETE FROM revoked_tokens WHERE expires_at < $1",
        )
        .bind(Utc::now())
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(deleted)
    }
}

