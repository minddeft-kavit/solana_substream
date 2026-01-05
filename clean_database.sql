-- This script will drop all existing tables and create fresh ones

-- Drop all existing event tables
DROP TABLE IF EXISTS approval_events CASCADE;
DROP TABLE IF EXISTS bundle_deposited_events CASCADE;
DROP TABLE IF EXISTS bundle_executed_events CASCADE;
DROP TABLE IF EXISTS bundle_tokens_claimed_events CASCADE;
DROP TABLE IF EXISTS bundle_withdrawn_events CASCADE;
DROP TABLE IF EXISTS claim_events CASCADE;
DROP TABLE IF EXISTS config_initialized_events CASCADE;
DROP TABLE IF EXISTS fee_updated_events CASCADE;
DROP TABLE IF EXISTS initial_buy_executed_events CASCADE;
DROP TABLE IF EXISTS locked_tokens_claimed_events CASCADE;
DROP TABLE IF EXISTS ownership_transferred_events CASCADE;
DROP TABLE IF EXISTS pool_completed_events CASCADE;
DROP TABLE IF EXISTS pool_created_events CASCADE;
DROP TABLE IF EXISTS pool_finalized_events CASCADE;
DROP TABLE IF EXISTS pool_removed_events CASCADE;
DROP TABLE IF EXISTS raydium_pool_created_events CASCADE;
DROP TABLE IF EXISTS stable_coins_updated_events CASCADE;
DROP TABLE IF EXISTS token_bought_events CASCADE;
DROP TABLE IF EXISTS token_sold_events CASCADE;
DROP TABLE IF EXISTS tokens_locked_events CASCADE;

-- Drop all existing instruction tables
DROP TABLE IF EXISTS add_stable_coins_instructions CASCADE;
DROP TABLE IF EXISTS burn_lp_tokens_instructions CASCADE;
DROP TABLE IF EXISTS buy_token_instructions CASCADE;
DROP TABLE IF EXISTS claim_locked_tokens_instructions CASCADE;
DROP TABLE IF EXISTS claim_token_instructions CASCADE;
DROP TABLE IF EXISTS close_config_instructions CASCADE;
DROP TABLE IF EXISTS create_prelaunch_instructions CASCADE;
DROP TABLE IF EXISTS create_raydium_pool_instructions CASCADE;
DROP TABLE IF EXISTS deposit_to_bundle_instructions CASCADE;
DROP TABLE IF EXISTS execute_bundle_buy_instructions CASCADE;
DROP TABLE IF EXISTS finalize_pool_raydium_instructions CASCADE;
DROP TABLE IF EXISTS get_token_amount_in_instructions CASCADE;
DROP TABLE IF EXISTS get_token_amount_out_instructions CASCADE;
DROP TABLE IF EXISTS initial_buy_instructions CASCADE;
DROP TABLE IF EXISTS initialize_instructions CASCADE;
DROP TABLE IF EXISTS initialize_tax_splitter_instructions CASCADE;
DROP TABLE IF EXISTS remove_pool_instructions CASCADE;
DROP TABLE IF EXISTS remove_stable_coins_instructions CASCADE;
DROP TABLE IF EXISTS sell_token_instructions CASCADE;
DROP TABLE IF EXISTS set_bundle_buy_instructions CASCADE;
DROP TABLE IF EXISTS set_bundle_fee_instructions CASCADE;
DROP TABLE IF EXISTS set_fee_instructions CASCADE;
DROP TABLE IF EXISTS set_fee_receiver_instructions CASCADE;
DROP TABLE IF EXISTS set_require_raise_usd_instructions CASCADE;
DROP TABLE IF EXISTS set_routers_instructions CASCADE;
DROP TABLE IF EXISTS set_trading_fee_instructions CASCADE;
DROP TABLE IF EXISTS transfer_ownership_instructions CASCADE;
DROP TABLE IF EXISTS update_metadata_uri_instructions CASCADE;
DROP TABLE IF EXISTS withdraw_from_bundle_instructions CASCADE;

-- Drop any substreams metadata tables if they exist
DROP TABLE IF EXISTS substreams_history CASCADE;
DROP TABLE IF EXISTS cursors CASCADE;