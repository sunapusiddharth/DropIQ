-- Enable UUID extension
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Users table
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    email TEXT NOT NULL UNIQUE,
    auth0_id TEXT NOT NULL UNIQUE,
    storage_used BIGINT NOT NULL DEFAULT 0,
    storage_limit BIGINT NOT NULL DEFAULT 10737418240, -- 10GB in bytes
    tier TEXT NOT NULL DEFAULT 'Free',
    ip_address TEXT,
    last_login TIMESTAMP WITH TIME ZONE,
    is_active BOOLEAN NOT NULL DEFAULT true,
    two_factor_enabled BOOLEAN NOT NULL DEFAULT false,
    login_attempts INTEGER NOT NULL DEFAULT 0,
    last_login_attempt TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Files table
CREATE TABLE files (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL,
    name TEXT NOT NULL,
    path TEXT NOT NULL,
    size BIGINT NOT NULL DEFAULT 0,
    mime_type TEXT NOT NULL DEFAULT 'application/octet-stream',
    storage_provider TEXT NOT NULL DEFAULT 'local',
    storage_id TEXT NOT NULL,
    encrypted BOOLEAN NOT NULL DEFAULT false,
    parent_id UUID,
    is_folder BOOLEAN NOT NULL DEFAULT false,
    version INTEGER NOT NULL DEFAULT 1,
    checksum TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    deleted_at TIMESTAMP WITH TIME ZONE
);

-- Subscriptions table
CREATE TABLE subscriptions (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL,
    tier TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'Pending',
    current_period_start TIMESTAMP WITH TIME ZONE NOT NULL,
    current_period_end TIMESTAMP WITH TIME ZONE NOT NULL,
    cancel_at_period_end BOOLEAN NOT NULL DEFAULT false,
    price INTEGER NOT NULL,
    currency TEXT NOT NULL DEFAULT 'INR',
    payment_gateway_id TEXT,
    payment_method TEXT NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Subscription invoices table
CREATE TABLE subscription_invoices (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    subscription_id UUID NOT NULL,
    amount INTEGER NOT NULL,
    currency TEXT NOT NULL DEFAULT 'INR',
    status TEXT NOT NULL DEFAULT 'pending',
    payment_gateway_id TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    paid_at TIMESTAMP WITH TIME ZONE
);

-- Login history table
CREATE TABLE login_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL,
    ip_address TEXT NOT NULL,
    user_agent TEXT NOT NULL,
    success BOOLEAN NOT NULL DEFAULT true,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Shares table (already provided, but including for completeness)
CREATE TABLE shares (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    file_id UUID NOT NULL,
    user_id UUID NOT NULL,
    token TEXT NOT NULL UNIQUE,
    share_type TEXT NOT NULL DEFAULT 'link',
    permissions TEXT NOT NULL DEFAULT 'view',
    expires_at TIMESTAMP WITH TIME ZONE,
    password TEXT,
    download_count INTEGER NOT NULL DEFAULT 0,
    max_downloads INTEGER,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Share recipients table
CREATE TABLE share_recipients (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    share_id UUID NOT NULL,
    email TEXT NOT NULL,
    accessed_at TIMESTAMP WITH TIME ZONE,
    access_count INTEGER NOT NULL DEFAULT 0,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Share activities table
CREATE TABLE share_activities (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    share_id UUID NOT NULL,
    action TEXT NOT NULL,
    user_agent TEXT,
    ip_address TEXT,
    recipient_email TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- File metadata table
CREATE TABLE file_metadata (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    file_id UUID NOT NULL,
    categories TEXT[] NOT NULL DEFAULT '{}',
    tags TEXT[] NOT NULL DEFAULT '{}',
    dominant_colors TEXT[] NOT NULL DEFAULT '{}',
    objects_detected TEXT[] NOT NULL DEFAULT '{}',
    text_extracted TEXT,
    people_count INTEGER,
    quality_score FLOAT NOT NULL DEFAULT 0.5,
    aesthetic_score FLOAT NOT NULL DEFAULT 0.5,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Search history table
CREATE TABLE search_history (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL,
    query TEXT NOT NULL,
    filters JSONB,
    results_count INTEGER NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- User preferences for recommendations
CREATE TABLE user_ai_preferences (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    user_id UUID NOT NULL,
    preferred_categories TEXT[] NOT NULL DEFAULT '{}',
    preferred_colors TEXT[] NOT NULL DEFAULT '{}',
    preferred_subjects TEXT[] NOT NULL DEFAULT '{}',
    min_quality_score FLOAT NOT NULL DEFAULT 0.3,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- Payment webhook logs table
CREATE TABLE payment_webhook_logs (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    event_type TEXT NOT NULL,
    payload JSONB NOT NULL,
    signature TEXT,
    processed BOOLEAN NOT NULL DEFAULT false,
    error_message TEXT,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- AI processing queue table
CREATE TABLE ai_processing_queue (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    file_id UUID NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    priority INTEGER NOT NULL DEFAULT 0,
    attempts INTEGER NOT NULL DEFAULT 0,
    error_message TEXT,
    processed_at TIMESTAMP WITH TIME ZONE,
    created_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP WITH TIME ZONE NOT NULL DEFAULT NOW()
);

-- =============================================================================
-- INDEXES
-- =============================================================================

-- Users table indexes
CREATE INDEX idx_users_email ON users(email);
CREATE INDEX idx_users_auth0_id ON users(auth0_id);
CREATE INDEX idx_users_is_active ON users(is_active);
CREATE INDEX idx_users_tier ON users(tier);
CREATE INDEX idx_users_created_at ON users(created_at);

-- Files table indexes
CREATE INDEX idx_files_user_id ON files(user_id);
CREATE INDEX idx_files_parent_id ON files(parent_id);
CREATE INDEX idx_files_storage_provider ON files(storage_provider);
CREATE INDEX idx_files_is_folder ON files(is_folder);
CREATE INDEX idx_files_created_at ON files(created_at);
CREATE INDEX idx_files_deleted_at ON files(deleted_at) WHERE deleted_at IS NULL;
CREATE INDEX idx_files_user_id_parent_id ON files(user_id, parent_id);
CREATE INDEX idx_files_name ON files(name);
CREATE INDEX idx_files_mime_type ON files(mime_type);

-- Subscriptions table indexes
CREATE INDEX idx_subscriptions_user_id ON subscriptions(user_id);
CREATE INDEX idx_subscriptions_status ON subscriptions(status);
CREATE INDEX idx_subscriptions_tier ON subscriptions(tier);
CREATE INDEX idx_subscriptions_payment_gateway_id ON subscriptions(payment_gateway_id);
CREATE INDEX idx_subscriptions_current_period_end ON subscriptions(current_period_end);
CREATE INDEX idx_subscriptions_cancel_at_period_end ON subscriptions(cancel_at_period_end);

-- Subscription invoices table indexes
CREATE INDEX idx_subscription_invoices_subscription_id ON subscription_invoices(subscription_id);
CREATE INDEX idx_subscription_invoices_status ON subscription_invoices(status);
CREATE INDEX idx_subscription_invoices_payment_gateway_id ON subscription_invoices(payment_gateway_id);
CREATE INDEX idx_subscription_invoices_created_at ON subscription_invoices(created_at);

-- Login history table indexes
CREATE INDEX idx_login_history_user_id ON login_history(user_id);
CREATE INDEX idx_login_history_success ON login_history(success);
CREATE INDEX idx_login_history_created_at ON login_history(created_at);
CREATE INDEX idx_login_history_ip_address ON login_history(ip_address);

-- Shares table indexes
CREATE INDEX idx_shares_file_id ON shares(file_id);
CREATE INDEX idx_shares_user_id ON shares(user_id);
CREATE INDEX idx_shares_token ON shares(token);
CREATE INDEX idx_shares_share_type ON shares(share_type);
CREATE INDEX idx_shares_expires_at ON shares(expires_at);
CREATE INDEX idx_shares_created_at ON shares(created_at);
CREATE INDEX idx_shares_download_count ON shares(download_count);

-- Share recipients table indexes
CREATE INDEX idx_share_recipients_share_id ON share_recipients(share_id);
CREATE INDEX idx_share_recipients_email ON share_recipients(email);
CREATE INDEX idx_share_recipients_accessed_at ON share_recipients(accessed_at);
CREATE INDEX idx_share_recipients_created_at ON share_recipients(created_at);

-- Share activities table indexes
CREATE INDEX idx_share_activities_share_id ON share_activities(share_id);
CREATE INDEX idx_share_activities_action ON share_activities(action);
CREATE INDEX idx_share_activities_created_at ON share_activities(created_at);
CREATE INDEX idx_share_activities_ip_address ON share_activities(ip_address);

-- File metadata table indexes
CREATE INDEX idx_file_metadata_file_id ON file_metadata(file_id);
CREATE INDEX idx_file_metadata_categories ON file_metadata USING GIN(categories);
CREATE INDEX idx_file_metadata_tags ON file_metadata USING GIN(tags);
CREATE INDEX idx_file_metadata_objects_detected ON file_metadata USING GIN(objects_detected);
CREATE INDEX idx_file_metadata_quality_score ON file_metadata(quality_score);
CREATE INDEX idx_file_metadata_aesthetic_score ON file_metadata(aesthetic_score);
CREATE INDEX idx_file_metadata_created_at ON file_metadata(created_at);

-- Search history table indexes
CREATE INDEX idx_search_history_user_id ON search_history(user_id);
CREATE INDEX idx_search_history_query ON search_history USING GIN(to_tsvector('english', query));
CREATE INDEX idx_search_history_created_at ON search_history(created_at);
CREATE INDEX idx_search_history_filters ON search_history USING GIN(filters);

-- User AI preferences table indexes
CREATE INDEX idx_user_ai_preferences_user_id ON user_ai_preferences(user_id);
CREATE INDEX idx_user_ai_preferences_categories ON user_ai_preferences USING GIN(preferred_categories);
CREATE INDEX idx_user_ai_preferences_colors ON user_ai_preferences USING GIN(preferred_colors);
CREATE INDEX idx_user_ai_preferences_subjects ON user_ai_preferences USING GIN(preferred_subjects);

-- Payment webhook logs table indexes
CREATE INDEX idx_payment_webhook_logs_event_type ON payment_webhook_logs(event_type);
CREATE INDEX idx_payment_webhook_logs_processed ON payment_webhook_logs(processed);
CREATE INDEX idx_payment_webhook_logs_created_at ON payment_webhook_logs(created_at);

-- AI processing queue table indexes
CREATE INDEX idx_ai_processing_queue_file_id ON ai_processing_queue(file_id);
CREATE INDEX idx_ai_processing_queue_status ON ai_processing_queue(status);
CREATE INDEX idx_ai_processing_queue_priority ON ai_processing_queue(priority);
CREATE INDEX idx_ai_processing_queue_created_at ON ai_processing_queue(created_at);
CREATE INDEX idx_ai_processing_queue_processed_at ON ai_processing_queue(processed_at);

-- =============================================================================
-- PARTIAL INDEXES for better performance
-- =============================================================================

-- Partial index for active subscriptions
CREATE INDEX idx_subscriptions_active ON subscriptions(status) 
WHERE status = 'Active';

-- Partial index for pending AI processing tasks
CREATE INDEX idx_ai_processing_queue_pending ON ai_processing_queue(status) 
WHERE status = 'pending';

-- Partial index for non-deleted files
CREATE INDEX idx_files_not_deleted ON files(deleted_at) 
WHERE deleted_at IS NULL;

-- Partial index for active users
CREATE INDEX idx_users_active ON users(is_active) 
WHERE is_active = true;

-- Partial index for expired shares
CREATE INDEX idx_shares_expired ON shares(expires_at) 
WHERE expires_at < NOW();

-- =============================================================================
-- COMPOSITE INDEXES for complex queries
-- =============================================================================

-- Composite index for user file browsing
CREATE INDEX idx_files_user_parent_created ON files(user_id, parent_id, created_at);

-- Composite index for subscription management
CREATE INDEX idx_subscriptions_user_status ON subscriptions(user_id, status);

-- Composite index for share analytics
CREATE INDEX idx_share_activities_share_action_date ON share_activities(share_id, action, created_at);

-- Composite index for file search
CREATE INDEX idx_file_metadata_search ON file_metadata 
USING GIN(categories, tags, objects_detected);

-- Composite index for user storage analysis
CREATE INDEX idx_users_storage_analysis ON users(tier, storage_used, storage_limit);

-- =============================================================================
-- FUNCTIONAL INDEXES
-- =============================================================================

-- Index for case-insensitive email search
CREATE INDEX idx_users_email_lower ON users(LOWER(email));

-- Index for file size ranges
CREATE INDEX idx_files_size_range ON files(size) 
WHERE size > 104857600; -- Files larger than 100MB

-- Index for high-quality images
CREATE INDEX idx_file_metadata_high_quality ON file_metadata(quality_score) 
WHERE quality_score > 0.8;

-- Index for recent AI processing
CREATE INDEX idx_ai_processing_queue_recent ON ai_processing_queue(created_at) 
WHERE created_at > NOW() - INTERVAL '7 days';

-- =============================================================================
-- COMMENTS ON TABLES AND COLUMNS
-- =============================================================================

COMMENT ON TABLE users IS 'Stores user accounts and their storage information';
COMMENT ON COLUMN users.storage_limit IS 'Storage limit in bytes';
COMMENT ON COLUMN users.tier IS 'Subscription tier: Free, Basic, Premium, Enterprise';

COMMENT ON TABLE files IS 'Stores file metadata and storage information';
COMMENT ON COLUMN files.storage_id IS 'Identifier used by the storage provider';
COMMENT ON COLUMN files.checksum IS 'File checksum for integrity verification';

COMMENT ON TABLE subscriptions IS 'Manages user subscription plans and billing';
COMMENT ON COLUMN subscriptions.payment_gateway_id IS 'External payment gateway identifier';

COMMENT ON TABLE file_metadata IS 'Stores AI-generated metadata for files';
COMMENT ON COLUMN file_metadata.quality_score IS 'AI-assessed quality score (0-1)';
COMMENT ON COLUMN file_metadata.aesthetic_score IS 'AI-assessed aesthetic score (0-1)';

COMMENT ON TABLE ai_processing_queue IS 'Queue for AI file processing tasks';
COMMENT ON COLUMN ai_processing_queue.priority IS 'Processing priority (0=low, 10=high)';