# Authentication & Authorization Service (IAM Lite)

Enterprise-grade authentication and authorization service built with Rust, designed for production use with security, scalability, and maintainability as core principles.

## Features

- **Secure Authentication**
  - Argon2 password hashing with salt
  - JWT-based access and refresh tokens
  - Token rotation on refresh
  - Token revocation support

- **Authorization (RBAC)**
  - Role-based access control
  - Permission-based authorization
  - Middleware-based enforcement

- **Security Controls**
  - Account lockout after failed login attempts
  - Rate limiting for login and general requests
  - HTTPS-only token transport (configured via reverse proxy)
  - Zero plaintext secrets

- **Scalability**
  - Stateless access token validation
  - Horizontal scaling friendly
  - Connection pooling
  - Efficient database queries with proper indexing

## Architecture

```
src/
 ├── auth/           # Authentication service layer
 ├── middleware/     # Auth, rate limiting, RBAC middleware
 ├── crypto/         # Password hashing, JWT operations
 ├── repository/     # Database access layer
 ├── models/         # Data models and DTOs
 ├── config/         # Configuration management
 ├── handlers/       # HTTP request handlers
 └── main.rs         # Application entry point
```

## Technology Stack

- **Language**: Rust 2021
- **Web Framework**: Axum 0.7
- **Database**: PostgreSQL
- **Crypto**: Argon2, JWT
- **Async Runtime**: Tokio

## Prerequisites

- Rust 1.70+ (with cargo)
- PostgreSQL 12+
- (Optional) Redis for caching (future enhancement)

## Setup

1. **Clone and navigate to the project**
   ```bash
   cd auth_sys
   ```

2. **Set up environment variables**
   ```bash
   cp .env.example .env
   # Edit .env with your configuration
   ```

3. **Set up PostgreSQL database**
   ```bash
   createdb auth_sys
   # Or use your preferred method
   ```

4. **Update DATABASE_URL in .env**
   ```
   DATABASE_URL=postgresql://user:password@localhost:5432/auth_sys
   ```

5. **Generate secure JWT secrets**
   ```bash
   # Generate random secrets (use in production)
   openssl rand -base64 32
   ```

6. **Build and run migrations**
   ```bash
   cargo build --release
   cargo run
   ```

   Migrations will run automatically on startup.

## API Endpoints

### Authentication

#### POST /auth/login
Login and receive access/refresh tokens.

**Request:**
```json
{
  "email": "user@example.com",
  "password": "securepassword"
}
```

**Response:**
```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

#### POST /auth/refresh
Refresh access token using refresh token.

**Request:**
```json
{
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

**Response:**
```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

#### POST /auth/logout
Revoke refresh token (requires authentication).

**Request:**
```json
{
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

#### GET /auth/me
Get current authenticated user information (requires authentication).

**Headers:**
```
Authorization: Bearer <access_token>
```

**Response:**
```json
{
  "id": "uuid",
  "email": "user@example.com",
  "is_active": true,
  "roles": [...]
}
```

### Health Check

#### GET /health
Service health check.

## Database Schema

- **users**: User accounts with password hashes
- **roles**: Role definitions
- **permissions**: Permission definitions (resource:action format)
- **user_roles**: User-role assignments
- **role_permissions**: Role-permission assignments
- **refresh_tokens**: Stored refresh tokens (hashed)
- **revoked_tokens**: Revoked access token JTI list

## Security Considerations

1. **Secrets Management**: Never commit `.env` files. Use secret management services in production (AWS Secrets Manager, HashiCorp Vault, etc.)

2. **HTTPS**: Always use HTTPS in production. Configure reverse proxy (nginx, Traefik) for TLS termination.

3. **Token Storage**: 
   - Access tokens: Stateless, stored client-side
   - Refresh tokens: Hashed in database, rotated on use

4. **Rate Limiting**: Configured per endpoint. Adjust based on your traffic patterns.

5. **Account Lockout**: Configurable lockout duration after failed attempts.

## Production Deployment

1. **Environment Variables**: Use secure secret management
2. **Database**: Use connection pooling, read replicas for scale
3. **Monitoring**: Add Prometheus metrics, distributed tracing
4. **Logging**: Structured logging with correlation IDs
5. **Health Checks**: Implement readiness/liveness probes
6. **Scaling**: Stateless design allows horizontal scaling
7. **Caching**: Consider Redis for permission caching at scale

## Development

```bash
# Run with hot reload (requires cargo-watch)
cargo watch -x run

# Run tests
cargo test

# Check code
cargo clippy

# Format code
cargo fmt
```

## License

This is an enterprise-grade authentication service template. Customize as needed for your organization.

