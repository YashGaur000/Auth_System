-- Seed default roles
INSERT INTO roles (id, name, description) VALUES
    ('00000000-0000-0000-0000-000000000001', 'ADMIN', 'Administrator with full access'),
    ('00000000-0000-0000-0000-000000000002', 'USER', 'Standard user with basic access')
ON CONFLICT (name) DO NOTHING;

-- Seed default permissions
INSERT INTO permissions (id, name, resource, action) VALUES
    -- Order permissions
    ('10000000-0000-0000-0000-000000000001', 'order:create', 'order', 'create'),
    ('10000000-0000-0000-0000-000000000002', 'order:read', 'order', 'read'),
    ('10000000-0000-0000-0000-000000000003', 'order:update', 'order', 'update'),
    ('10000000-0000-0000-0000-000000000004', 'order:cancel', 'order', 'cancel'),
    ('10000000-0000-0000-0000-000000000005', 'order:delete', 'order', 'delete'),
    -- User permissions
    ('10000000-0000-0000-0000-000000000006', 'user:read', 'user', 'read'),
    ('10000000-0000-0000-0000-000000000007', 'user:update', 'user', 'update'),
    ('10000000-0000-0000-0000-000000000008', 'user:delete', 'user', 'delete')
ON CONFLICT (name) DO NOTHING;

-- Assign permissions to ADMIN role
INSERT INTO role_permissions (role_id, permission_id) 
SELECT 
    '00000000-0000-0000-0000-000000000001'::UUID,
    id
FROM permissions
ON CONFLICT DO NOTHING;

-- Assign basic permissions to USER role
INSERT INTO role_permissions (role_id, permission_id) 
SELECT 
    '00000000-0000-0000-0000-000000000002'::UUID,
    id
FROM permissions
WHERE name IN ('order:create', 'order:read', 'order:update', 'order:cancel', 'user:read')
ON CONFLICT DO NOTHING;

