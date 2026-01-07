-- -- Events Tables
-- CREATE TABLE IF NOT EXISTS approval_events (
--     trx_hash TEXT PRIMARY KEY,
--     owner TEXT,
--     spender TEXT,
--     value BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_approval_events_trx_hash ON approval_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_approval_events_owner ON approval_events (owner);

-- CREATE TABLE IF NOT EXISTS bundle_deposited_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     depositor TEXT,
--     amount BIGINT,
--     total_deposits BIGINT,
--     deposited_token BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_bundle_deposited_events_trx_hash ON bundle_deposited_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_bundle_deposited_events_pool ON bundle_deposited_events (pool);

-- CREATE TABLE IF NOT EXISTS bundle_executed_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     executor TEXT,
--     total_deposits BIGINT,
--     tokens_received BIGINT,
--     executor_bonus BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_bundle_executed_events_trx_hash ON bundle_executed_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_bundle_executed_events_pool ON bundle_executed_events (pool);

-- CREATE TABLE IF NOT EXISTS bundle_tokens_claimed_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     claimer TEXT,
--     tokens_claimed BIGINT,
--     deposit_amount BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_bundle_tokens_claimed_events_trx_hash ON bundle_tokens_claimed_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_bundle_tokens_claimed_events_pool ON bundle_tokens_claimed_events (pool);

-- CREATE TABLE IF NOT EXISTS bundle_withdrawn_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     withdrawer TEXT,
--     amount BIGINT,
--     remaining_deposits BIGINT,
--     withdrawn_token BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_bundle_withdrawn_events_trx_hash ON bundle_withdrawn_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_bundle_withdrawn_events_pool ON bundle_withdrawn_events (pool);

-- CREATE TABLE IF NOT EXISTS claim_events (
--     trx_hash TEXT PRIMARY KEY,
--     token TEXT,
--     claimers TEXT  -- JSON string
-- );
-- CREATE INDEX IF NOT EXISTS idx_claim_events_trx_hash ON claim_events (trx_hash);

-- CREATE TABLE IF NOT EXISTS config_initialized_events (
--     trx_hash TEXT PRIMARY KEY,
--     owner TEXT,
--     fee_receiver TEXT,
--     fee BIGINT,
--     trading_fee BIGINT,
--     bundle_fee BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_config_initialized_events_trx_hash ON config_initialized_events (trx_hash);

-- CREATE TABLE IF NOT EXISTS fee_updated_events (
--     trx_hash TEXT PRIMARY KEY,
--     fee_type BIGINT,
--     old_value BIGINT,
--     new_value BIGINT,
--     updated_by TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_fee_updated_events_trx_hash ON fee_updated_events (trx_hash);

-- CREATE TABLE IF NOT EXISTS initial_buy_executed_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     creator TEXT,
--     stable_amount BIGINT,
--     tokens_received BIGINT,
--     is_locked BOOLEAN
-- );
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_trx_hash ON initial_buy_executed_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_pool ON initial_buy_executed_events (pool);

-- CREATE TABLE IF NOT EXISTS locked_tokens_claimed_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     claimer TEXT,
--     amount BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_locked_tokens_claimed_events_trx_hash ON locked_tokens_claimed_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_locked_tokens_claimed_events_pool ON locked_tokens_claimed_events (pool);

-- CREATE TABLE IF NOT EXISTS ownership_transferred_events (
--     trx_hash TEXT PRIMARY KEY,
--     old_owner TEXT,
--     new_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_ownership_transferred_events_trx_hash ON ownership_transferred_events (trx_hash);

-- CREATE TABLE IF NOT EXISTS pool_completed_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     project_mint TEXT,
--     final_price BIGINT,
--     total_raised BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_pool_completed_events_trx_hash ON pool_completed_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_pool_completed_events_pool ON pool_completed_events (pool);

-- CREATE TABLE IF NOT EXISTS pool_created_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     project_mint TEXT,
--     creator TEXT,
--     params TEXT,  -- JSON string
--     limit_params TEXT  -- JSON string
-- );
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_trx_hash ON pool_created_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_pool ON pool_created_events (pool);

-- CREATE TABLE IF NOT EXISTS pool_finalized_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     project_mint TEXT,
--     raydium_pool TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_pool_finalized_events_trx_hash ON pool_finalized_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_pool_finalized_events_pool ON pool_finalized_events (pool);

-- CREATE TABLE IF NOT EXISTS pool_removed_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     project_mint TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_pool_removed_events_trx_hash ON pool_removed_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_pool_removed_events_pool ON pool_removed_events (pool);

-- CREATE TABLE IF NOT EXISTS raydium_pool_created_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     raydium_pool TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_raydium_pool_created_events_trx_hash ON raydium_pool_created_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_raydium_pool_created_events_pool ON raydium_pool_created_events (pool);

-- CREATE TABLE IF NOT EXISTS stable_coins_updated_events (
--     trx_hash TEXT PRIMARY KEY,
--     coins TEXT,  -- JSON string
--     is_added BOOLEAN
-- );
-- CREATE INDEX IF NOT EXISTS idx_stable_coins_updated_events_trx_hash ON stable_coins_updated_events (trx_hash);

-- CREATE TABLE IF NOT EXISTS token_bought_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     buyer TEXT,
--     stable_in BIGINT,
--     project_out BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_trx_hash ON token_bought_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_pool ON token_bought_events (pool);

-- CREATE TABLE IF NOT EXISTS token_sold_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     seller TEXT,
--     project_in BIGINT,
--     stable_out BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_trx_hash ON token_sold_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_pool ON token_sold_events (pool);

-- CREATE TABLE IF NOT EXISTS tokens_locked_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT,
--     locker TEXT,
--     amount BIGINT
-- );
-- CREATE INDEX IF NOT EXISTS idx_tokens_locked_events_trx_hash ON tokens_locked_events (trx_hash);
-- CREATE INDEX IF NOT EXISTS idx_tokens_locked_events_pool ON tokens_locked_events (pool);

-- -- Instructions Tables
-- CREATE TABLE IF NOT EXISTS add_stable_coins_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     coin TEXT,
--     acct_config_acc TEXT,
--     acct_signer TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_add_stable_coins_instructions_trx_hash ON add_stable_coins_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS burn_lp_tokens_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_pool TEXT,
--     acct_project_mint TEXT,
--     acct_pool_authority TEXT,
--     acct_pool_lp_ata TEXT,
--     acct_lp_mint TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_burn_lp_tokens_instructions_trx_hash ON burn_lp_tokens_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS buy_token_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     stable_amount_in BIGINT,
--     acct_config_acc TEXT,
--     acct_pool_acc TEXT,
--     acct_project_mint TEXT,
--     acct_stable_mint TEXT,
--     acct_sender TEXT,
--     acct_sender_stable_ata TEXT,
--     acct_locked_tokens TEXT,
--     acct_wallet_balance TEXT,
--     acct_recipient TEXT,
--     acct_recipient_project_ata TEXT,
--     acct_pool_stable_ata TEXT,
--     acct_pool_project_ata TEXT,
--     acct_fee_receiver_stable_ata TEXT,
--     acct_fee_receiver TEXT,
--     acct_tax_receiver TEXT,
--     acct_tax_receiver_ata TEXT,
--     acct_pool_authority TEXT,
--     acct_raydium_program TEXT,
--     acct_raydium_pool_state TEXT,
--     acct_raydium_amm_config TEXT,
--     acct_raydium_token_0_vault TEXT,
--     acct_raydium_token_1_vault TEXT,
--     acct_raydium_observation_state TEXT,
--     acct_raydium_tick_array_0 TEXT,
--     acct_raydium_tick_array_1 TEXT,
--     acct_raydium_tick_array_2 TEXT,
--     acct_raydium_authority TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_buy_token_instructions_trx_hash ON buy_token_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS claim_locked_tokens_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_pool TEXT,
--     acct_project_mint TEXT,
--     acct_pool_authority TEXT,
--     acct_pool_project_ata TEXT,
--     acct_locked_tokens TEXT,
--     acct_claimer TEXT,
--     acct_claimer_project_ata TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_claim_locked_tokens_instructions_trx_hash ON claim_locked_tokens_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS claim_token_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_pool TEXT,
--     acct_project_mint TEXT,
--     acct_pool_authority TEXT,
--     acct_bundle_project_ata TEXT,
--     acct_deposit_rec TEXT,
--     acct_bundle_pool TEXT,
--     acct_claimer TEXT,
--     acct_claimer_project_ata TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_claim_token_instructions_trx_hash ON claim_token_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS close_config_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_config_acc TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_close_config_instructions_trx_hash ON close_config_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS create_prelaunch_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     params_dex_router TEXT,
--     params_name TEXT,
--     params_symbol TEXT,
--     params_buy_tax BIGINT,
--     params_sell_tax BIGINT,
--     params_tax_receiver TEXT,
--     params_creator TEXT,
--     params_creator_percentage BIGINT,
--     params_pair_token TEXT,
--     params_start_price BIGINT,
--     params_end_price BIGINT,
--     params_min_deposit BIGINT,
--     params_max_deposit BIGINT,
--     params_url TEXT,
--     params_raydium_fee_tier BIGINT,
--     params_use_raydium BOOLEAN,
--     limit_params_g_limit_period BIGINT,
--     limit_params_g_limit_percent BIGINT,
--     limit_params_w_limit_period BIGINT,
--     limit_params_w_limit_percent BIGINT,
--     limit_params_g_timestamp BIGINT,
--     limit_params_g_price BIGINT,
--     acct_creator TEXT,
--     acct_config_acc TEXT,
--     acct_pool_acc TEXT,
--     acct_pool_authority TEXT,
--     acct_payer TEXT,
--     acct_metadata_account TEXT,
--     acct_creator_stable_account TEXT,
--     acct_fee_receiver_account TEXT,
--     acct_mint_account TEXT,
--     acct_pool_project_ata TEXT,
--     acct_pool_stable_ata TEXT,
--     acct_stable_mint TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_create_prelaunch_instructions_trx_hash ON create_prelaunch_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS create_raydium_pool_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_config_acc TEXT,
--     acct_pool_acc TEXT,
--     acct_pool_authority TEXT,
--     acct_pool_project_ata TEXT,
--     acct_pool_stable_ata TEXT,
--     acct_bundle_pool TEXT,
--     acct_creator TEXT,
--     acct_mint_account TEXT,
--     acct_stable_mint TEXT,
--     acct_raydium_program TEXT,
--     acct_raydium_amm_config TEXT,
--     acct_raydium_authority TEXT,
--     acct_raydium_pool_state TEXT,
--     acct_raydium_token_0_mint TEXT,
--     acct_raydium_token_1_mint TEXT,
--     acct_raydium_lp_mint TEXT,
--     acct_raydium_creator_token_0 TEXT,
--     acct_raydium_creator_token_1 TEXT,
--     acct_raydium_creator_lp_token TEXT,
--     acct_raydium_token_0_vault TEXT,
--     acct_raydium_token_1_vault TEXT,
--     acct_raydium_create_pool_fee TEXT,
--     acct_raydium_observation_state TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_create_raydium_pool_instructions_trx_hash ON create_raydium_pool_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS deposit_to_bundle_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     amount BIGINT,
--     acct_pool_acc TEXT,
--     acct_project_mint TEXT,
--     acct_stable_mint TEXT,
--     acct_bundle_deposit TEXT,
--     acct_bundle_pool TEXT,
--     acct_bundle_stable_ata TEXT,
--     acct_bundle_project_ata TEXT,
--     acct_depositor TEXT,
--     acct_depositor_stable_ata TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_deposit_to_bundle_instructions_trx_hash ON deposit_to_bundle_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS execute_bundle_buy_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_config TEXT,
--     acct_pool TEXT,
--     acct_bundle_pool TEXT,
--     acct_bundle_stable_ata TEXT,
--     acct_bundle_project_ata TEXT,
--     acct_project_mint TEXT,
--     acct_stable_mint TEXT,
--     acct_executor_stable_ata TEXT,
--     acct_executor_project_ata TEXT,
--     acct_fee_receiver_stable_ata TEXT,
--     acct_raydium_program TEXT,
--     acct_raydium_pool_state TEXT,
--     acct_raydium_amm_config TEXT,
--     acct_raydium_token_0_vault TEXT,
--     acct_raydium_token_1_vault TEXT,
--     acct_raydium_observation_state TEXT,
--     acct_raydium_authority TEXT,
--     acct_executor TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_execute_bundle_buy_instructions_trx_hash ON execute_bundle_buy_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS finalize_pool_raydium_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_config_acc TEXT,
--     acct_pool_acc TEXT,
--     acct_pool_authority TEXT,
--     acct_pool_project_ata TEXT,
--     acct_pool_stable_ata TEXT,
--     acct_creator TEXT,
--     acct_project_mint TEXT,
--     acct_stable_mint TEXT,
--     acct_creator_project_ata TEXT,
--     acct_creator_stable_ata TEXT,
--     acct_fee_receiver TEXT,
--     acct_fee_receiver_project_ata TEXT,
--     acct_fee_receiver_stable_ata TEXT,
--     acct_payer TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_finalize_pool_raydium_instructions_trx_hash ON finalize_pool_raydium_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS get_token_amount_in_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     token_in TEXT,
--     token_out TEXT,
--     amount_out BIGINT,
--     acct_config_acc TEXT,
--     acct_pool_in TEXT,
--     acct_pool_out TEXT,
--     acct_raydium_pool_state TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_get_token_amount_in_instructions_trx_hash ON get_token_amount_in_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS get_token_amount_out_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     token_in TEXT,
--     token_out TEXT,
--     amount_in BIGINT,
--     acct_config_acc TEXT,
--     acct_pool_in TEXT,
--     acct_pool_out TEXT,
--     acct_raydium_pool_state TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_get_token_amount_out_instructions_trx_hash ON get_token_amount_out_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS initial_buy_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     stable_amount_in BIGINT,
--     acct_config_acc TEXT,
--     acct_pool TEXT,
--     acct_creator TEXT,
--     acct_creator_stable_ata TEXT,
--     acct_creator_project_ata TEXT,
--     acct_creator_locked_tokens TEXT,
--     acct_wallet_balance TEXT,
--     acct_pool_authority TEXT,
--     acct_pool_stable_ata TEXT,
--     acct_pool_project_ata TEXT,
--     acct_project_mint TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_instructions_trx_hash ON initial_buy_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS initialize_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     fee_receiver TEXT,
--     fee BIGINT,
--     trading_fee BIGINT,
--     require_raise_usd BIGINT,
--     dex_routers TEXT,  -- JSON string
--     bundle_fee BIGINT,
--     acct_config_acc TEXT,
--     acct_signer TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_initialize_instructions_trx_hash ON initialize_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS initialize_tax_splitter_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_tax_splitter TEXT,
--     acct_config_acc TEXT,
--     acct_payer TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_initialize_tax_splitter_instructions_trx_hash ON initialize_tax_splitter_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS remove_pool_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_config_acc TEXT,
--     acct_pool TEXT,
--     acct_project_mint TEXT,
--     acct_authority TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_remove_pool_instructions_trx_hash ON remove_pool_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS remove_stable_coins_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     coin TEXT,
--     acct_config_acc TEXT,
--     acct_signer TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_remove_stable_coins_instructions_trx_hash ON remove_stable_coins_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS sell_token_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     project_amount_in BIGINT,
--     acct_config_acc TEXT,
--     acct_pool_acc TEXT,
--     acct_project_mint TEXT,
--     acct_stable_mint TEXT,
--     acct_sender TEXT,
--     acct_sender_project_ata TEXT,
--     acct_locked_tokens TEXT,
--     acct_wallet_balance TEXT,
--     acct_recipient TEXT,
--     acct_recipient_stable_ata TEXT,
--     acct_pool_project_ata TEXT,
--     acct_pool_stable_ata TEXT,
--     acct_fee_receiver_stable_ata TEXT,
--     acct_fee_receiver TEXT,
--     acct_tax_receiver TEXT,
--     acct_tax_receiver_ata TEXT,
--     acct_pool_authority TEXT,
--     acct_raydium_program TEXT,
--     acct_raydium_pool_state TEXT,
--     acct_raydium_amm_config TEXT,
--     acct_raydium_token_0_vault TEXT,
--     acct_raydium_token_1_vault TEXT,
--     acct_raydium_observation_state TEXT,
--     acct_raydium_tick_array_0 TEXT,
--     acct_raydium_tick_array_1 TEXT,
--     acct_raydium_tick_array_2 TEXT,
--     acct_raydium_authority TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_sell_token_instructions_trx_hash ON sell_token_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS set_bundle_buy_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_config_acc TEXT,
--     acct_new_bundler TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_set_bundle_buy_instructions_trx_hash ON set_bundle_buy_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS set_bundle_fee_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     bundle_fee BIGINT,
--     acct_config_acc TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_set_bundle_fee_instructions_trx_hash ON set_bundle_fee_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS set_fee_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     fee BIGINT,
--     acct_config_acc TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_set_fee_instructions_trx_hash ON set_fee_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS set_fee_receiver_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     fee_receiver TEXT,
--     acct_config_acc TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_set_fee_receiver_instructions_trx_hash ON set_fee_receiver_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS set_require_raise_usd_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     require_raise_usd BIGINT,
--     acct_config_acc TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_set_require_raise_usd_instructions_trx_hash ON set_require_raise_usd_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS set_routers_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     routers TEXT,  -- JSON string
--     is_allowed BOOLEAN,
--     acct_config_acc TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_set_routers_instructions_trx_hash ON set_routers_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS set_trading_fee_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     trading_fee BIGINT,
--     acct_config_acc TEXT,
--     acct_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_set_trading_fee_instructions_trx_hash ON set_trading_fee_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS transfer_ownership_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_config_acc TEXT,
--     acct_owner TEXT,
--     acct_new_owner TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_transfer_ownership_instructions_trx_hash ON transfer_ownership_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS update_metadata_uri_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     uri TEXT,
--     acct_pool_acc TEXT,
--     acct_project_mint TEXT,
--     acct_creator TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_update_metadata_uri_instructions_trx_hash ON update_metadata_uri_instructions (trx_hash);

-- CREATE TABLE IF NOT EXISTS withdraw_from_bundle_instructions (
--     trx_hash TEXT PRIMARY KEY,
--     acct_pool TEXT,
--     acct_project_mint TEXT,
--     acct_stable_mint TEXT,
--     acct_deposit_rec TEXT,
--     acct_bundle_pool TEXT,
--     acct_bundle_stable_ata TEXT,
--     acct_withdrawer TEXT,
--     acct_withdrawer_stable_ata TEXT
-- );
-- CREATE INDEX IF NOT EXISTS idx_withdraw_from_bundle_instructions_trx_hash ON withdraw_from_bundle_instructions (trx_hash);
























-- -- Initial Buy Executed Events Table
-- CREATE TABLE IF NOT EXISTS initial_buy_executed_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT NOT NULL,
--     creator TEXT NOT NULL,
--     stable_amount BIGINT NOT NULL,
--     tokens_received BIGINT NOT NULL,
--     is_locked BOOLEAN NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
-- );
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_pool ON initial_buy_executed_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_creator ON initial_buy_executed_events (creator);
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_created_at ON initial_buy_executed_events (created_at);

-- -- Pool Created Events Table
-- CREATE TABLE IF NOT EXISTS pool_created_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT NOT NULL,
--     project_mint TEXT NOT NULL,
--     creator TEXT NOT NULL,
--     pair_token TEXT NOT NULL,
--     start_price BIGINT NOT NULL,
--     end_price BIGINT NOT NULL,
--     require_raise_usd BIGINT NOT NULL,
--     has_wallet_limits BOOLEAN NOT NULL,
--     use_raydium BOOLEAN NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
-- );
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_pool ON pool_created_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_project_mint ON pool_created_events (project_mint);
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_creator ON pool_created_events (creator);
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_created_at ON pool_created_events (created_at);

-- -- Token Bought Events Table
-- CREATE TABLE IF NOT EXISTS token_bought_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT NOT NULL,
--     buyer TEXT NOT NULL,
--     recipient TEXT NOT NULL,
--     stable_amount_in BIGINT NOT NULL,
--     project_tokens_out BIGINT NOT NULL,
--     is_locked BOOLEAN NOT NULL,
--     new_price BIGINT NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
-- );
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_pool ON token_bought_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_buyer ON token_bought_events (buyer);
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_recipient ON token_bought_events (recipient);
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_created_at ON token_bought_events (created_at);

-- -- Token Sold Events Table
-- CREATE TABLE IF NOT EXISTS token_sold_events (
--     trx_hash TEXT PRIMARY KEY,
--     pool TEXT NOT NULL,
--     seller TEXT NOT NULL,
--     recipient TEXT NOT NULL,
--     project_amount_in BIGINT NOT NULL,
--     stable_amount_out BIGINT NOT NULL,
--     from_locked BOOLEAN NOT NULL,
--     new_price BIGINT NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
-- );
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_pool ON token_sold_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_seller ON token_sold_events (seller);
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_recipient ON token_sold_events (recipient);
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_created_at ON token_sold_events (created_at);





















-- -- Initial Buy Executed Events
-- CREATE TABLE IF NOT EXISTS initial_buy_executed_events (
--     trx_hash TEXT NOT NULL,
--     ordinal BIGINT NOT NULL,
--     pool TEXT NOT NULL,
--     creator TEXT NOT NULL,
--     stable_amount BIGINT NOT NULL,
--     tokens_received BIGINT NOT NULL,
--     is_locked BOOLEAN NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
--     PRIMARY KEY (trx_hash, ordinal)
-- );
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_pool ON initial_buy_executed_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_creator ON initial_buy_executed_events (creator);

-- -- Pool Created Events
-- CREATE TABLE IF NOT EXISTS pool_created_events (
--     trx_hash TEXT NOT NULL,
--     ordinal BIGINT NOT NULL,
--     pool TEXT NOT NULL,
--     project_mint TEXT NOT NULL,
--     creator TEXT NOT NULL,
--     pair_token TEXT NOT NULL,
--     start_price BIGINT NOT NULL,
--     end_price BIGINT NOT NULL,
--     require_raise_usd BIGINT NOT NULL,
--     has_wallet_limits BOOLEAN NOT NULL,
--     use_raydium BOOLEAN NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
--     PRIMARY KEY (trx_hash, ordinal)
-- );
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_pool ON pool_created_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_pool_created_events_project_mint ON pool_created_events (project_mint);

-- -- Token Bought Events
-- CREATE TABLE IF NOT EXISTS token_bought_events (
--     trx_hash TEXT NOT NULL,
--     ordinal BIGINT NOT NULL,
--     pool TEXT NOT NULL,
--     buyer TEXT NOT NULL,
--     recipient TEXT NOT NULL,
--     stable_amount_in BIGINT NOT NULL,
--     project_tokens_out BIGINT NOT NULL,
--     is_locked BOOLEAN NOT NULL,
--     new_price BIGINT NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
--     PRIMARY KEY (trx_hash, ordinal)
-- );
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_pool ON token_bought_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_token_bought_events_recipient ON token_bought_events (recipient);

-- -- Token Sold Events
-- CREATE TABLE IF NOT EXISTS token_sold_events (
--     trx_hash TEXT NOT NULL,
--     ordinal BIGINT NOT NULL,
--     pool TEXT NOT NULL,
--     seller TEXT NOT NULL,
--     recipient TEXT NOT NULL,
--     project_amount_in BIGINT NOT NULL,
--     stable_amount_out BIGINT NOT NULL,
--     from_locked BOOLEAN NOT NULL,
--     new_price BIGINT NOT NULL,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
--     PRIMARY KEY (trx_hash, ordinal)
-- );
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_pool ON token_sold_events (pool);
-- CREATE INDEX IF NOT EXISTS idx_token_sold_events_seller ON token_sold_events (seller);

-- -- ==================== DERIVED TABLES ====================

-- -- Tokens (metadata)
-- CREATE TABLE IF NOT EXISTS tokens (
--     id TEXT PRIMARY KEY, -- project_mint
--     pool_address TEXT NOT NULL,
--     name TEXT NOT NULL,
--     symbol TEXT NOT NULL,
--     g_limit_percent TEXT,
--     g_limit_period TEXT,
--     w_limit_percent TEXT,
--     w_limit_period TEXT,
--     created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
--     last_fetched_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
-- );
-- CREATE INDEX IF NOT EXISTS idx_tokens_pool_address ON tokens (pool_address);
-- CREATE INDEX IF NOT EXISTS idx_tokens_symbol ON tokens (symbol);

-- -- Token Holders (balance tracking)
-- CREATE TABLE IF NOT EXISTS token_holders (
--     address TEXT NOT NULL,
--     token_id TEXT NOT NULL,
--     balance DECIMAL(40,0) DEFAULT 0,
--     last_updated TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
--     PRIMARY KEY (address, token_id)
-- );
-- CREATE INDEX IF NOT EXISTS idx_token_holders_token_id ON token_holders (token_id);
-- CREATE INDEX IF NOT EXISTS idx_token_holders_balance ON token_holders (balance DESC);

-- -- Buys (normalized)
-- CREATE TABLE IF NOT EXISTS buys (
--     tx_hash TEXT PRIMARY KEY,
--     recipient TEXT NOT NULL,
--     token_id TEXT NOT NULL,
--     stable_amount_in BIGINT NOT NULL,
--     token_amount_out BIGINT NOT NULL,
--     block_number BIGINT,
--     block_timestamp TIMESTAMP,
--     log_index INTEGER
-- );
-- CREATE INDEX IF NOT EXISTS idx_buys_token_id ON buys (token_id);
-- CREATE INDEX IF NOT EXISTS idx_buys_recipient ON buys (recipient);
-- CREATE INDEX IF NOT EXISTS idx_buys_timestamp ON buys (block_timestamp DESC);

-- -- Sells (normalized)
-- CREATE TABLE IF NOT EXISTS sells (
--     tx_hash TEXT PRIMARY KEY,
--     recipient TEXT NOT NULL,
--     token_id TEXT NOT NULL,
--     stable_amount_out BIGINT NOT NULL,
--     token_amount_in BIGINT NOT NULL,
--     block_number BIGINT,
--     block_timestamp TIMESTAMP,
--     log_index INTEGER
-- );
-- CREATE INDEX IF NOT EXISTS idx_sells_token_id ON sells (token_id);
-- CREATE INDEX IF NOT EXISTS idx_sells_recipient ON sells (recipient);
-- CREATE INDEX IF NOT EXISTS idx_sells_timestamp ON sells (block_timestamp DESC);

-- -- ==================== SYSTEM TABLES ====================

-- -- Cursor tracking (for Substreams)
-- CREATE TABLE IF NOT EXISTS cursors (
--     id TEXT PRIMARY KEY,
--     cursor TEXT NOT NULL,
--     block_num BIGINT,
--     block_id TEXT
-- );





















CREATE TABLE IF NOT EXISTS initial_buy_executed_events (
    trxHash TEXT NOT NULL,
    ordinal BIGINT NOT NULL,
    pool TEXT NOT NULL,
    creator TEXT NOT NULL,
    stableAmount BIGINT NOT NULL,
    tokensReceived BIGINT NOT NULL,
    isLocked BOOLEAN NOT NULL,
    newPrice BIGINT NOT NULL DEFAULT 0,
    createdAt TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (trxHash, ordinal)
);
CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_pool ON initial_buy_executed_events (pool);
CREATE INDEX IF NOT EXISTS idx_initial_buy_executed_events_creator ON initial_buy_executed_events (creator);

CREATE TABLE IF NOT EXISTS pool_created_events (
    trxHash TEXT NOT NULL,
    ordinal BIGINT NOT NULL,
    pool TEXT NOT NULL,
    projectMint TEXT NOT NULL,
    creator TEXT NOT NULL,
    pairToken TEXT NOT NULL,
    startPrice BIGINT NOT NULL,
    endPrice BIGINT NOT NULL,
    requireRaiseUsd BIGINT NOT NULL,
    hasWalletLimits BOOLEAN NOT NULL,
    useRaydium BOOLEAN NOT NULL,
    createdAt TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (trxHash, ordinal)
);
CREATE INDEX IF NOT EXISTS idx_pool_created_events_pool ON pool_created_events (pool);
CREATE INDEX IF NOT EXISTS idx_pool_created_events_project_mint ON pool_created_events (projectMint);

CREATE TABLE IF NOT EXISTS token_bought_events (
    trxHash TEXT NOT NULL,
    ordinal BIGINT NOT NULL,
    pool TEXT NOT NULL,
    buyer TEXT NOT NULL,
    recipient TEXT NOT NULL,
    stableAmountIn BIGINT NOT NULL,
    projectTokensOut BIGINT NOT NULL,
    isLocked BOOLEAN NOT NULL,
    newPrice BIGINT NOT NULL,
    createdAt TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (trxHash, ordinal)
);
CREATE INDEX IF NOT EXISTS idx_token_bought_events_pool ON token_bought_events (pool);
CREATE INDEX IF NOT EXISTS idx_token_bought_events_recipient ON token_bought_events (recipient);

CREATE TABLE IF NOT EXISTS token_sold_events (
    trxHash TEXT NOT NULL,
    ordinal BIGINT NOT NULL,
    pool TEXT NOT NULL,
    seller TEXT NOT NULL,
    recipient TEXT NOT NULL,
    projectAmountIn BIGINT NOT NULL,
    stableAmountOut BIGINT NOT NULL,
    fromLocked BOOLEAN NOT NULL,
    newPrice BIGINT NOT NULL,
    createdAt TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (trxHash, ordinal)
);
CREATE INDEX IF NOT EXISTS idx_token_sold_events_pool ON token_sold_events (pool);
CREATE INDEX IF NOT EXISTS idx_token_sold_events_seller ON token_sold_events (seller);

CREATE TABLE IF NOT EXISTS tokens (
    id TEXT PRIMARY KEY, -- projectMint
    poolAddress TEXT NOT NULL,
    name TEXT NOT NULL,
    symbol TEXT NOT NULL,
    gLimitPercent TEXT,
    gLimitPeriod TEXT,
    wLimitPercent TEXT,
    wLimitPeriod TEXT,
    createdAt TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    lastFetchedAt TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);
CREATE INDEX IF NOT EXISTS idx_tokens_pool_address ON tokens (poolAddress);
CREATE INDEX IF NOT EXISTS idx_tokens_symbol ON tokens (symbol);

CREATE TABLE IF NOT EXISTS tokenHolders (
    address TEXT NOT NULL,
    token TEXT NOT NULL,
    balance DECIMAL(40,0) DEFAULT 0,
    lastUpdated TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    logIndex INTEGER,
    PRIMARY KEY (address, token)
);
CREATE INDEX IF NOT EXISTS idx_token_holders_token ON tokenHolders (token);
CREATE INDEX IF NOT EXISTS idx_token_holders_balance ON tokenHolders (balance DESC);

CREATE TABLE IF NOT EXISTS buys (
    id TEXT PRIMARY KEY,
    recipient TEXT NOT NULL,
    token TEXT NOT NULL,
    stableAmountIn BIGINT NOT NULL,
    tokenAmountOut BIGINT NOT NULL,
    blockNumber BIGINT,
    blockTimestamp BIGINT,
    logIndex INTEGER
);
CREATE INDEX IF NOT EXISTS idx_buys_token ON buys (token);
CREATE INDEX IF NOT EXISTS idx_buys_recipient ON buys (recipient);
CREATE INDEX IF NOT EXISTS idx_buys_timestamp ON buys (blockTimestamp DESC);

CREATE TABLE IF NOT EXISTS sells (
    id TEXT PRIMARY KEY,
    recipient TEXT NOT NULL,
    token TEXT NOT NULL,
    stableAmountOut BIGINT NOT NULL,
    tokenAmountIn BIGINT NOT NULL,
    blockNumber BIGINT,
    blockTimestamp BIGINT,
    logIndex INTEGER
);
CREATE INDEX IF NOT EXISTS idx_sells_token ON sells (token);
CREATE INDEX IF NOT EXISTS idx_sells_recipient ON sells (recipient);
CREATE INDEX IF NOT EXISTS idx_sells_timestamp ON sells (blockTimestamp DESC);

CREATE TABLE IF NOT EXISTS cursors (
    id TEXT PRIMARY KEY,
    cursor TEXT NOT NULL,
    block_num BIGINT,
    block_id TEXT
);