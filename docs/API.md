# API Documentation

## Base URL
```
http://localhost:3000
```

## Authentication

All authenticated endpoints require a Bearer token in the Authorization header:
```
Authorization: Bearer <access_token>
```

## Endpoints

### Health Check

#### GET /health
Check service health status.

**Response:**
```json
{
  "status": "healthy",
  "service": "auth_sys"
}
```

### Authentication

#### POST /auth/login
Authenticate user and receive access/refresh tokens.

**Request Body:**
```json
{
  "email": "user@example.com",
  "password": "password123"
}
```

**Response (200 OK):**
```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

**Error Responses:**
- `401 Unauthorized`: Invalid credentials
- `403 Forbidden`: Account locked or inactive
- `429 Too Many Requests`: Rate limit exceeded
- `400 Bad Request`: Validation error

#### POST /auth/refresh
Refresh access token using refresh token. The refresh token is rotated (old one revoked, new one issued).

**Request Body:**
```json
{
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

**Response (200 OK):**
```json
{
  "access_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9...",
  "token_type": "Bearer",
  "expires_in": 900
}
```

**Error Responses:**
- `401 Unauthorized`: Invalid or expired refresh token
- `403 Forbidden`: Account inactive

#### POST /auth/logout
Revoke refresh token. Requires authentication.

**Headers:**
```
Authorization: Bearer <access_token>
```

**Request Body:**
```json
{
  "refresh_token": "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
}
```

**Response (200 OK):**
```json
{
  "message": "Logged out successfully"
}
```

#### GET /auth/me
Get current authenticated user information.

**Headers:**
```
Authorization: Bearer <access_token>
```

**Response (200 OK):**
```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "email": "user@example.com",
  "is_active": true,
  "roles": [
    {
      "id": "00000000-0000-0000-0000-000000000002",
      "name": "USER",
      "description": "Standard user with basic access",
      "permissions": []
    }
  ]
}
```

## Token Structure

### Access Token Claims
```json
{
  "sub": "user-uuid",
  "email": "user@example.com",
  "roles": ["USER", "ADMIN"],
  "permissions": ["order:create", "order:read"],
  "exp": 1234567890,
  "iat": 1234567890,
  "jti": "token-uuid"
}
```

### Refresh Token Claims
```json
{
  "sub": "user-uuid",
  "token_id": "refresh-token-db-uuid",
  "exp": 1234567890,
  "iat": 1234567890
}
```

## Error Response Format

All errors follow this format:
```json
{
  "error": "Error type",
  "message": "Detailed error message"
}
```

## Rate Limiting

- Login endpoint: 5 requests per minute (configurable)
- General endpoints: 100 requests per minute (configurable)

Rate limit exceeded responses include `429 Too Many Requests` status.

## Security Notes

1. **HTTPS**: Always use HTTPS in production
2. **Token Storage**: 
   - Store access tokens in memory (not localStorage)
   - Store refresh tokens securely (httpOnly cookies recommended)
3. **Token Expiration**: Access tokens expire in 15 minutes (configurable)
4. **Account Lockout**: Accounts lock after 5 failed login attempts (configurable)

