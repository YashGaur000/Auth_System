use crate::config::Config;
use crate::crypto::CryptoService;
use crate::error::{AuthError, Result};
use crate::models::{
    LoginRequest, LoginResponse, RefreshTokenRequest, RefreshTokenResponse, User,
};
use crate::repository::{RoleRepository, TokenRepository, UserRepository};
use chrono::{Duration, Utc};
use sqlx::PgPool;
use uuid::Uuid;

pub struct AuthService {
    pub pool: PgPool,
    config: Config,
}

impl AuthService {
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self { pool, config }
    }

    /// Authenticate user and issue tokens
    pub async fn login(&self, req: LoginRequest) -> Result<LoginResponse> {
        // Find user
        let user = UserRepository::find_by_email(&self.pool, &req.email)
            .await?
            .ok_or(AuthError::InvalidCredentials)?;

        // Check if account is locked
        if let Some(locked_until) = user.locked_until {
            if locked_until > Utc::now() {
                return Err(AuthError::AccountLocked);
            }
        }

        // Check if account is active
        if !user.is_active {
            return Err(AuthError::AccountInactive);
        }

        // Verify password
        let password_valid = CryptoService::verify_password(&req.password, &user.password_hash)
            .map_err(|e| AuthError::Crypto(e.to_string()))?;

        if !password_valid {
            // Increment failed attempts
            UserRepository::increment_failed_attempts(&self.pool, user.id).await?;

            // Lock account if max attempts reached
            if user.failed_login_attempts + 1 >= self.config.security.max_login_attempts as i32 {
                let locked_until = Utc::now()
                    + Duration::seconds(self.config.security.account_lockout_duration_seconds);
                UserRepository::lock_account(&self.pool, user.id, locked_until).await?;
            }

            return Err(AuthError::InvalidCredentials);
        }

        // Reset failed attempts on successful login
        UserRepository::reset_failed_attempts(&self.pool, user.id).await?;

        // Get user roles and permissions
        let roles = UserRepository::get_user_roles(&self.pool, user.id).await?;
        let permissions = UserRepository::get_user_permissions(&self.pool, user.id).await?;

        let role_names: Vec<String> = roles.iter().map(|r| r.name.clone()).collect();

        // Generate access token
        let access_token = CryptoService::generate_access_token(
            user.id,
            &user.email,
            role_names.clone(),
            permissions.clone(),
            &self.config.jwt.access_token_secret,
            self.config.jwt.access_token_ttl_seconds,
        )?;

        // Generate refresh token ID first
        let refresh_token_id = Uuid::new_v4();
        let refresh_token_expires_at = Utc::now()
            + Duration::seconds(self.config.jwt.refresh_token_ttl_seconds);

        // Generate refresh token JWT
        let refresh_token = CryptoService::generate_refresh_token(
            user.id,
            refresh_token_id,
            &self.config.jwt.refresh_token_secret,
            self.config.jwt.refresh_token_ttl_seconds,
        )?;

        // Hash the refresh token for storage
        let refresh_token_hash = CryptoService::hash_refresh_token(&refresh_token)?;

        // Store refresh token in database
        TokenRepository::create_refresh_token(
            &self.pool,
            refresh_token_id,
            user.id,
            &refresh_token_hash,
            refresh_token_expires_at,
        )
        .await?;

        Ok(LoginResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.jwt.access_token_ttl_seconds,
        })
    }

    /// Refresh access token using refresh token
    pub async fn refresh_token(&self, req: RefreshTokenRequest) -> Result<RefreshTokenResponse> {
        // Verify refresh token
        let claims = CryptoService::verify_refresh_token(
            &req.refresh_token,
            &self.config.jwt.refresh_token_secret,
        )?;

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AuthError::InvalidToken)?;
        let token_id = Uuid::parse_str(&claims.token_id)
            .map_err(|_| AuthError::InvalidToken)?;

        // Check if refresh token exists and is valid
        let token_record = TokenRepository::find_refresh_token_by_id(&self.pool, token_id)
            .await?
            .ok_or(AuthError::InvalidToken)?;

        if token_record.revoked {
            return Err(AuthError::TokenRevoked);
        }

        if token_record.expires_at < Utc::now() {
            return Err(AuthError::TokenExpired);
        }

        // Verify token hash matches
        let hash_valid = CryptoService::verify_refresh_token_hash(
            &req.refresh_token,
            &token_record.token_hash,
        )?;

        if !hash_valid {
            return Err(AuthError::InvalidToken);
        }

        // Get user
        let user = UserRepository::find_by_id(&self.pool, user_id)
            .await?
            .ok_or(AuthError::InvalidToken)?;

        if !user.is_active {
            return Err(AuthError::AccountInactive);
        }

        // Revoke old refresh token (rotation)
        TokenRepository::revoke_refresh_token(&self.pool, token_id).await?;

        // Get user roles and permissions
        let roles = UserRepository::get_user_roles(&self.pool, user.id).await?;
        let permissions = UserRepository::get_user_permissions(&self.pool, user.id).await?;

        let role_names: Vec<String> = roles.iter().map(|r| r.name.clone()).collect();

        // Generate new access token
        let access_token = CryptoService::generate_access_token(
            user.id,
            &user.email,
            role_names.clone(),
            permissions.clone(),
            &self.config.jwt.access_token_secret,
            self.config.jwt.access_token_ttl_seconds,
        )?;

        // Generate new refresh token ID
        let new_refresh_token_id = Uuid::new_v4();
        let refresh_token_expires_at = Utc::now()
            + Duration::seconds(self.config.jwt.refresh_token_ttl_seconds);

        // Generate new refresh token JWT
        let refresh_token = CryptoService::generate_refresh_token(
            user.id,
            new_refresh_token_id,
            &self.config.jwt.refresh_token_secret,
            self.config.jwt.refresh_token_ttl_seconds,
        )?;

        // Hash the refresh token for storage
        let refresh_token_hash = CryptoService::hash_refresh_token(&refresh_token)?;

        // Store new refresh token in database
        TokenRepository::create_refresh_token(
            &self.pool,
            new_refresh_token_id,
            user.id,
            &refresh_token_hash,
            refresh_token_expires_at,
        )
        .await?;

        Ok(RefreshTokenResponse {
            access_token,
            refresh_token,
            token_type: "Bearer".to_string(),
            expires_in: self.config.jwt.access_token_ttl_seconds,
        })
    }

    /// Logout - revoke refresh token
    pub async fn logout(&self, refresh_token: &str) -> Result<()> {
        let claims = CryptoService::verify_refresh_token(
            refresh_token,
            &self.config.jwt.refresh_token_secret,
        )?;

        let token_id = Uuid::parse_str(&claims.token_id)
            .map_err(|_| AuthError::InvalidToken)?;

        TokenRepository::revoke_refresh_token(&self.pool, token_id).await?;

        Ok(())
    }

    /// Validate access token and return user info
    pub async fn validate_access_token(&self, token: &str) -> Result<User> {
        let claims = CryptoService::verify_access_token(
            token,
            &self.config.jwt.access_token_secret,
        )?;

        // Check revocation if enabled
        if self.config.security.token_revocation_check {
            let is_revoked = TokenRepository::is_access_token_revoked(&self.pool, &claims.jti)
                .await?;

            if is_revoked {
                return Err(AuthError::TokenRevoked);
            }
        }

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| AuthError::InvalidToken)?;

        let user = UserRepository::find_by_id(&self.pool, user_id)
            .await?
            .ok_or(AuthError::InvalidToken)?;

        if !user.is_active {
            return Err(AuthError::AccountInactive);
        }

        Ok(user)
    }
}

