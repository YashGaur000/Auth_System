use crate::error::{AuthError, Result};
use crate::models::{Role, User};
use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

pub struct UserRepository;

impl UserRepository {
    /// Find user by email
    pub async fn find_by_email(pool: &PgPool, email: &str) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, password_hash, is_active, failed_login_attempts, locked_until, created_at, updated_at 
             FROM users 
             WHERE email = $1",
        )
        .bind(email)
        .fetch_optional(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(user)
    }

    /// Find user by ID
    pub async fn find_by_id(pool: &PgPool, user_id: Uuid) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT id, email, password_hash, is_active, failed_login_attempts, locked_until, created_at, updated_at 
             FROM users 
             WHERE id = $1",
        )
        .bind(user_id)
        .fetch_optional(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(user)
    }

    /// Increment failed login attempts
    pub async fn increment_failed_attempts(pool: &PgPool, user_id: Uuid) -> Result<()> {
        sqlx::query(
            "UPDATE users 
             SET failed_login_attempts = failed_login_attempts + 1, 
                 updated_at = $1 
             WHERE id = $2",
        )
        .bind(Utc::now())
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(())
    }

    /// Lock account
    pub async fn lock_account(
        pool: &PgPool,
        user_id: Uuid,
        locked_until: chrono::DateTime<Utc>,
    ) -> Result<()> {
        sqlx::query(
            "UPDATE users 
             SET locked_until = $1, 
                 updated_at = $2 
             WHERE id = $3",
        )
        .bind(locked_until)
        .bind(Utc::now())
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(())
    }

    /// Reset failed login attempts
    pub async fn reset_failed_attempts(pool: &PgPool, user_id: Uuid) -> Result<()> {
        sqlx::query(
            "UPDATE users 
             SET failed_login_attempts = 0, 
                 locked_until = NULL, 
                 updated_at = $1 
             WHERE id = $2",
        )
        .bind(Utc::now())
        .bind(user_id)
        .execute(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(())
    }

    /// Get user roles
    pub async fn get_user_roles(pool: &PgPool, user_id: Uuid) -> Result<Vec<Role>> {
        let roles = sqlx::query_as::<_, Role>(
            "SELECT r.id, r.name, r.description, r.created_at, r.updated_at 
             FROM roles r
             INNER JOIN user_roles ur ON r.id = ur.role_id
             WHERE ur.user_id = $1",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(roles)
    }

    /// Get user permissions (via roles)
    pub async fn get_user_permissions(pool: &PgPool, user_id: Uuid) -> Result<Vec<String>> {
        let permissions: Vec<(String,)> = sqlx::query_as(
            "SELECT DISTINCT p.name 
             FROM permissions p
             INNER JOIN role_permissions rp ON p.id = rp.permission_id
             INNER JOIN user_roles ur ON rp.role_id = ur.role_id
             WHERE ur.user_id = $1",
        )
        .bind(user_id)
        .fetch_all(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(permissions.into_iter().map(|(p,)| p).collect())
    }
}

