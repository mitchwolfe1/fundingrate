-- Enable TimescaleDB extension
CREATE EXTENSION IF NOT EXISTS timescaledb;

-- Exchanges table
CREATE TABLE IF NOT EXISTS exchanges (
    id SERIAL PRIMARY KEY,
    name VARCHAR(50) UNIQUE NOT NULL,
    funding_type VARCHAR(20) NOT NULL CHECK (funding_type IN ('discrete', 'continuous')),
    payment_frequency_seconds INTEGER, -- NULL for continuous
    api_url TEXT NOT NULL,
    ws_url TEXT,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Tokens table
CREATE TABLE IF NOT EXISTS tokens (
    id SERIAL PRIMARY KEY,
    symbol VARCHAR(20) UNIQUE NOT NULL,
    name VARCHAR(100),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Exchange-specific token mappings
CREATE TABLE IF NOT EXISTS exchange_tokens (
    id SERIAL PRIMARY KEY,
    exchange_id INTEGER NOT NULL REFERENCES exchanges(id),
    token_id INTEGER NOT NULL REFERENCES tokens(id),
    exchange_symbol VARCHAR(50) NOT NULL, -- e.g., 'BTC-USD-PERP' for Paradex, 'BTC' for Hyperliquid
    asset_id INTEGER, -- For Hyperliquid's integer-based system
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(exchange_id, token_id),
    UNIQUE(exchange_id, exchange_symbol)
);

-- Historical funding payments (for discrete exchanges like Hyperliquid)
CREATE TABLE IF NOT EXISTS funding_payments (
    time TIMESTAMPTZ NOT NULL,
    exchange_id INTEGER NOT NULL REFERENCES exchanges(id),
    token_id INTEGER NOT NULL REFERENCES tokens(id),
    rate DECIMAL(20, 10) NOT NULL, -- 8-hour rate
    hourly_rate DECIMAL(20, 10), -- rate / 8 for Hyperliquid
    payment_amount DECIMAL(20, 10),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create hypertable for funding_payments
SELECT create_hypertable('funding_payments', 'time', if_not_exists => TRUE);

-- Funding index snapshots (for continuous exchanges like Paradex)
CREATE TABLE IF NOT EXISTS funding_index_snapshots (
    time TIMESTAMPTZ NOT NULL,
    exchange_id INTEGER NOT NULL REFERENCES exchanges(id),
    token_id INTEGER NOT NULL REFERENCES tokens(id),
    funding_index DECIMAL(30, 10) NOT NULL,
    funding_premium DECIMAL(20, 10), -- 8h premium
    funding_rate DECIMAL(20, 10), -- derived rate
    mark_price DECIMAL(20, 8),
    oracle_price DECIMAL(20, 8),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create hypertable for funding_index_snapshots
SELECT create_hypertable('funding_index_snapshots', 'time', if_not_exists => TRUE);

-- Current/predicted funding rates (unified view)
CREATE TABLE IF NOT EXISTS funding_rates_current (
    time TIMESTAMPTZ NOT NULL,
    exchange_id INTEGER NOT NULL REFERENCES exchanges(id),
    token_id INTEGER NOT NULL REFERENCES tokens(id),
    rate_8h DECIMAL(20, 10) NOT NULL, -- standardized 8-hour rate
    rate_1h DECIMAL(20, 10) NOT NULL, -- standardized 1-hour rate
    rate_apr DECIMAL(20, 10) NOT NULL, -- annualized for comparison
    next_payment_time TIMESTAMPTZ, -- NULL for continuous
    premium DECIMAL(20, 10), -- premium component
    mark_price DECIMAL(20, 8),
    index_price DECIMAL(20, 8),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create hypertable for funding_rates_current
SELECT create_hypertable('funding_rates_current', 'time', if_not_exists => TRUE);

-- Market metadata
CREATE TABLE IF NOT EXISTS market_metadata (
    time TIMESTAMPTZ NOT NULL,
    exchange_id INTEGER NOT NULL REFERENCES exchanges(id),
    token_id INTEGER NOT NULL REFERENCES tokens(id),
    volume_24h DECIMAL(30, 8),
    open_interest DECIMAL(30, 8),
    bid_price DECIMAL(20, 8),
    ask_price DECIMAL(20, 8),
    liquidity_score DECIMAL(10, 4), -- 0-1 score for liquidity assessment
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create hypertable for market_metadata
SELECT create_hypertable('market_metadata', 'time', if_not_exists => TRUE);

-- Indexes for performance
CREATE INDEX idx_funding_payments_exchange_token ON funding_payments(exchange_id, token_id, time DESC);
CREATE INDEX idx_funding_index_exchange_token ON funding_index_snapshots(exchange_id, token_id, time DESC);
CREATE INDEX idx_funding_current_exchange_token ON funding_rates_current(exchange_id, token_id, time DESC);
CREATE INDEX idx_market_metadata_exchange_token ON market_metadata(exchange_id, token_id, time DESC);

-- Insert initial exchange data
INSERT INTO exchanges (name, funding_type, payment_frequency_seconds, api_url, ws_url) VALUES
    ('Hyperliquid', 'discrete', 3600, 'https://api.hyperliquid.xyz', 'wss://api.hyperliquid.xyz/ws'),
    ('Paradex', 'continuous', NULL, 'https://api.prod.paradex.trade/v1', 'wss://ws.api.prod.paradex.trade/v1')
ON CONFLICT (name) DO NOTHING;

-- Insert common tokens
INSERT INTO tokens (symbol, name) VALUES
    ('BTC', 'Bitcoin'),
    ('ETH', 'Ethereum'),
    ('SOL', 'Solana'),
    ('ARB', 'Arbitrum'),
    ('AVAX', 'Avalanche'),
    ('MATIC', 'Polygon'),
    ('OP', 'Optimism'),
    ('SUI', 'Sui'),
    ('SEI', 'Sei'),
    ('APT', 'Aptos')
ON CONFLICT (symbol) DO NOTHING;