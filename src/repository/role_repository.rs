use crate::error::{AuthError, Result};
use crate::models::Role;
use sqlx::PgPool;
use uuid::Uuid;

pub struct RoleRepository;

impl RoleRepository {
    /// Get role by name
    pub async fn find_by_name(pool: &PgPool, name: &str) -> Result<Option<Role>> {
        let role = sqlx::query_as::<_, Role>(
            "SELECT id, name, description, created_at, updated_at
             FROM roles
             WHERE name = $1",
        )
        .bind(name)
        .fetch_optional(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(role)
    }

    /// Get role by ID
    pub async fn find_by_id(pool: &PgPool, role_id: Uuid) -> Result<Option<Role>> {
        let role = sqlx::query_as::<_, Role>(
            "SELECT id, name, description, created_at, updated_at
             FROM roles
             WHERE id = $1",
        )
        .bind(role_id)
        .fetch_optional(pool)
        .await
        .map_err(AuthError::Database)?;

        Ok(role)
    }
}

