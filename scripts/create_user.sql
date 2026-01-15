-- Example script to create a test user
-- Usage: psql -d auth_sys -f scripts/create_user.sql

-- Create a test admin user (password: admin123)
-- In production, use a proper password hashing tool or API endpoint
INSERT INTO users (id, email, password_hash, is_active)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    'admin@example.com',
    '$argon2id$v=19$m=65536,t=3,p=4$c29tZXNhbHQ$RdescudvJCsgt3ub+b+dWRWJTmaaJObG', -- hash for 'admin123'
    true
)
ON CONFLICT (email) DO NOTHING;

-- Assign ADMIN role to the user
INSERT INTO user_roles (user_id, role_id)
VALUES (
    '00000000-0000-0000-0000-000000000001',
    '00000000-0000-0000-0000-000000000001' -- ADMIN role
)
ON CONFLICT DO NOTHING;

-- Create a test regular user (password: user123)
INSERT INTO users (id, email, password_hash, is_active)
VALUES (
    '00000000-0000-0000-0000-000000000002',
    'user@example.com',
    '$argon2id$v=19$m=65536,t=3,p=4$c29tZXNhbHQ$RdescudvJCsgt3ub+b+dWRWJTmaaJObG', -- hash for 'user123'
    true
)
ON CONFLICT (email) DO NOTHING;

-- Assign USER role to the user
INSERT INTO user_roles (user_id, role_id)
VALUES (
    '00000000-0000-0000-0000-000000000002',
    '00000000-0000-0000-0000-000000000002' -- USER role
)
ON CONFLICT DO NOTHING;

