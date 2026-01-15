# Architecture Documentation

## System Overview

This is an enterprise-grade authentication and authorization service built with Rust, designed for production use with emphasis on security, scalability, and maintainability.

## Design Principles

1. **Security First**: Zero plaintext secrets, secure password hashing, token revocation
2. **Stateless**: Access tokens are stateless JWTs for horizontal scalability
3. **Separation of Concerns**: Clear boundaries between layers
4. **Fail-Safe**: Defensive programming, explicit error handling
5. **Observable**: Structured logging, ready for metrics and tracing

## Architecture Layers

### 1. Presentation Layer (Handlers)
- **Location**: `src/handlers.rs`
- **Responsibility**: HTTP request/response handling, validation
- **Dependencies**: Service layer, models

### 2. Middleware Layer
- **Location**: `src/middleware/`
- **Components**:
  - **Auth Middleware**: Validates access tokens, extracts user
  - **RBAC Middleware**: Enforces role/permission-based access
  - **Rate Limiting**: Protects against abuse

### 3. Service Layer
- **Location**: `src/auth/`
- **Responsibility**: Business logic orchestration
- **Key Operations**:
  - User authentication
  - Token generation and validation
  - Account lockout management
  - Token rotation

### 4. Repository Layer
- **Location**: `src/repository/`
- **Responsibility**: Database access abstraction
- **Components**:
  - User repository
  - Token repository
  - Role repository

### 5. Crypto Layer
- **Location**: `src/crypto.rs`
- **Responsibility**: Cryptographic operations
- **Operations**:
  - Password hashing (Argon2)
  - JWT generation and verification
  - Token hashing

### 6. Data Layer
- **Location**: `src/models.rs`, `migrations/`
- **Responsibility**: Data models and database schema

## Data Flow

### Login Flow
```
Client → Handler → Service → Repository → Database
                ↓
            Crypto (hash password, generate tokens)
                ↓
Client ← Handler ← Service ← Repository ← Database
```

### Token Validation Flow
```
Request → Auth Middleware → Service → Crypto (verify JWT)
                                    ↓
                            Repository (check revocation)
                                    ↓
                            Extract user → Attach to request
```

## Database Schema

### Core Tables
- **users**: User accounts with password hashes
- **roles**: Role definitions
- **permissions**: Permission definitions (resource:action)
- **user_roles**: Many-to-many user-role mapping
- **role_permissions**: Many-to-many role-permission mapping
- **refresh_tokens**: Stored refresh tokens (hashed)
- **revoked_tokens**: Revoked access token JTI list

### Indexing Strategy
- Primary keys on all tables
- Unique constraints on email, role names, permission names
- Indexes on foreign keys and frequently queried fields
- Indexes on expiration dates for cleanup operations

## Security Architecture

### Password Security
- **Algorithm**: Argon2id (memory-hard, resistant to GPU attacks)
- **Storage**: Hashed with salt, never plaintext
- **Verification**: Constant-time comparison

### Token Security
- **Access Tokens**: Short-lived (15 min), stateless JWTs
- **Refresh Tokens**: Long-lived (30 days), hashed in database
- **Rotation**: Refresh tokens rotated on use
- **Revocation**: Access tokens via JTI blacklist, refresh tokens via DB flag

### Account Security
- **Lockout**: Configurable attempts and duration
- **Rate Limiting**: Per-endpoint rate limits
- **Validation**: Input validation at handler level

## Scalability Considerations

### Horizontal Scaling
- **Stateless Design**: Access tokens validated without DB lookup
- **Connection Pooling**: SQLx connection pool for database
- **No Session State**: All state in tokens or database

### Performance Optimizations
- **Database Indexes**: Optimized queries
- **Connection Pooling**: Reuse database connections
- **Efficient Queries**: Single queries for user roles/permissions

### Future Enhancements
- Redis caching for permissions
- Read replicas for database
- Distributed rate limiting
- Token blacklist caching

## Error Handling

### Error Types
- **AuthError**: Centralized error type with HTTP status mapping
- **Validation**: Input validation errors
- **Database**: SQLx errors wrapped
- **Crypto**: Cryptographic operation errors

### Error Response Format
```json
{
  "error": "Error type",
  "message": "Detailed message"
}
```

## Configuration Management

### Environment Variables
- Server configuration (host, port)
- Database connection
- JWT secrets and TTLs
- Security settings
- Rate limiting thresholds

### Configuration Loading
- Loads from `.env` file
- Sensible defaults where appropriate
- Fails fast on missing required values

## Observability

### Logging
- Structured logging with `tracing`
- Configurable log levels
- Request tracing

### Future Additions
- Prometheus metrics
- Distributed tracing (OpenTelemetry)
- Health check endpoints with detailed status

## Testing Strategy

### Unit Tests
- Service layer logic
- Crypto operations
- Repository methods

### Integration Tests
- API endpoints
- Database operations
- Middleware behavior

### Security Tests
- Password hashing verification
- Token validation
- Rate limiting
- Account lockout

## Deployment Considerations

### Production Checklist
- [ ] Secure JWT secrets (use secret management)
- [ ] HTTPS/TLS termination
- [ ] Database connection security
- [ ] Environment variable security
- [ ] Monitoring and alerting
- [ ] Backup strategy
- [ ] Disaster recovery plan

### Containerization
- Dockerfile for containerization
- Multi-stage builds for smaller images
- Health checks configured

### CI/CD
- Automated testing
- Security scanning
- Deployment pipelines

