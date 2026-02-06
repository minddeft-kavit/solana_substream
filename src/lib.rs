// mod idl;
// mod pb;
// use anchor_lang::AnchorDeserialize;
// use anchor_lang::Discriminator;
// use base64::prelude::*;
// use pb::substreams::v1::program::ApprovalEvent;
// use pb::substreams::v1::program::BundleDepositedEvent;
// use pb::substreams::v1::program::BundleExecutedEvent;
// use pb::substreams::v1::program::BundleTokensClaimedEvent;
// use pb::substreams::v1::program::BundleWithdrawnEvent;
// use pb::substreams::v1::program::ClaimEvent;
// use pb::substreams::v1::program::ConfigInitializedEvent;
// use pb::substreams::v1::program::FeeUpdatedEvent;
// use pb::substreams::v1::program::InitialBuyExecutedEvent;
// use pb::substreams::v1::program::LockedTokensClaimedEvent;
// use pb::substreams::v1::program::OwnershipTransferredEvent;
// use pb::substreams::v1::program::PoolCompletedEvent;
// use pb::substreams::v1::program::PoolCreatedEvent;
// use pb::substreams::v1::program::PoolFinalizedEvent;
// use pb::substreams::v1::program::PoolRemovedEvent;
// use pb::substreams::v1::program::RaydiumPoolCreatedEvent;
// use pb::substreams::v1::program::StableCoinsUpdatedEvent;
// use pb::substreams::v1::program::TokenBoughtEvent;
// use pb::substreams::v1::program::TokenSoldEvent;
// use pb::substreams::v1::program::TokensLockedEvent;
// use pb::substreams::v1::program::AddStableCoinsInstruction;
// use pb::substreams::v1::program::BurnLpTokensInstruction;
// use pb::substreams::v1::program::BuyTokenInstruction;
// use pb::substreams::v1::program::ClaimLockedTokensInstruction;
// use pb::substreams::v1::program::ClaimTokenInstruction;
// use pb::substreams::v1::program::CloseConfigInstruction;
// use pb::substreams::v1::program::CreatePrelaunchInstruction;
// use pb::substreams::v1::program::CreateRaydiumPoolInstruction;
// use pb::substreams::v1::program::DepositToBundleInstruction;
// use pb::substreams::v1::program::ExecuteBundleBuyInstruction;
// use pb::substreams::v1::program::FinalizePoolRaydiumInstruction;
// use pb::substreams::v1::program::GetTokenAmountInInstruction;
// use pb::substreams::v1::program::GetTokenAmountOutInstruction;
// use pb::substreams::v1::program::InitialBuyInstruction;
// use pb::substreams::v1::program::InitializeInstruction;
// use pb::substreams::v1::program::InitializeTaxSplitterInstruction;
// use pb::substreams::v1::program::RemovePoolInstruction;
// use pb::substreams::v1::program::RemoveStableCoinsInstruction;
// use pb::substreams::v1::program::SellTokenInstruction;
// use pb::substreams::v1::program::SetBundleBuyInstruction;
// use pb::substreams::v1::program::SetBundleFeeInstruction;
// use pb::substreams::v1::program::SetFeeInstruction;
// use pb::substreams::v1::program::SetFeeReceiverInstruction;
// use pb::substreams::v1::program::SetRequireRaiseUsdInstruction;
// use pb::substreams::v1::program::SetRoutersInstruction;
// use pb::substreams::v1::program::SetTradingFeeInstruction;
// use pb::substreams::v1::program::TransferOwnershipInstruction;
// use pb::substreams::v1::program::UpdateMetadataUriInstruction;
// use pb::substreams::v1::program::WithdrawFromBundleInstruction;
// use pb::substreams::v1::program::Claimer;
// use pb::substreams::v1::program::LimitParams;
// use pb::substreams::v1::program::Params;
// use sologger_log_context::programs_selector::ProgramsSelector;
// use sologger_log_context::sologger_log_context::LogContext;
// use substreams_solana::pb::sf::solana::r#type::v1::Block;
// use substreams_database_change::{pb::database::DatabaseChanges, tables::Tables};
// use serde_json;

// const PROGRAM_ID: &str = "H4fMREF6NGnuMTn4RMhaD6xmhxq89TNi3TZxgf6fnBjJ";
// #[substreams::handlers::map]
// fn db_out(blk: Block) -> Result<DatabaseChanges, substreams::errors::Error> {
//     let mut approval_event_list: Vec<ApprovalEvent> = Vec::new();
//     let mut bundle_deposited_event_list: Vec<BundleDepositedEvent> = Vec::new();
//     let mut bundle_executed_event_list: Vec<BundleExecutedEvent> = Vec::new();
//     let mut bundle_tokens_claimed_event_list: Vec<BundleTokensClaimedEvent> = Vec::new();
//     let mut bundle_withdrawn_event_list: Vec<BundleWithdrawnEvent> = Vec::new();
//     let mut claim_event_list: Vec<ClaimEvent> = Vec::new();
//     let mut config_initialized_event_list: Vec<ConfigInitializedEvent> = Vec::new();
//     let mut fee_updated_event_list: Vec<FeeUpdatedEvent> = Vec::new();
//     let mut initial_buy_executed_event_list: Vec<InitialBuyExecutedEvent> = Vec::new();
//     let mut locked_tokens_claimed_event_list: Vec<LockedTokensClaimedEvent> = Vec::new();
//     let mut ownership_transferred_event_list: Vec<OwnershipTransferredEvent> = Vec::new();
//     let mut pool_completed_event_list: Vec<PoolCompletedEvent> = Vec::new();
//     let mut pool_created_event_list: Vec<PoolCreatedEvent> = Vec::new();
//     let mut pool_finalized_event_list: Vec<PoolFinalizedEvent> = Vec::new();
//     let mut pool_removed_event_list: Vec<PoolRemovedEvent> = Vec::new();
//     let mut raydium_pool_created_event_list: Vec<RaydiumPoolCreatedEvent> = Vec::new();
//     let mut stable_coins_updated_event_list: Vec<StableCoinsUpdatedEvent> = Vec::new();
//     let mut token_bought_event_list: Vec<TokenBoughtEvent> = Vec::new();
//     let mut token_sold_event_list: Vec<TokenSoldEvent> = Vec::new();
//     let mut tokens_locked_event_list: Vec<TokensLockedEvent> = Vec::new();
//     let mut add_stable_coins_instruction_list: Vec<AddStableCoinsInstruction> = Vec::new();
//     let mut burn_lp_tokens_instruction_list: Vec<BurnLpTokensInstruction> = Vec::new();
//     let mut buy_token_instruction_list: Vec<BuyTokenInstruction> = Vec::new();
//     let mut claim_locked_tokens_instruction_list: Vec<ClaimLockedTokensInstruction> = Vec::new();
//     let mut claim_token_instruction_list: Vec<ClaimTokenInstruction> = Vec::new();
//     let mut close_config_instruction_list: Vec<CloseConfigInstruction> = Vec::new();
//     let mut create_prelaunch_instruction_list: Vec<CreatePrelaunchInstruction> = Vec::new();
//     let mut create_raydium_pool_instruction_list: Vec<CreateRaydiumPoolInstruction> = Vec::new();
//     let mut deposit_to_bundle_instruction_list: Vec<DepositToBundleInstruction> = Vec::new();
//     let mut execute_bundle_buy_instruction_list: Vec<ExecuteBundleBuyInstruction> = Vec::new();
//     let mut finalize_pool_raydium_instruction_list: Vec<FinalizePoolRaydiumInstruction> = Vec::new();
//     let mut get_token_amount_in_instruction_list: Vec<GetTokenAmountInInstruction> = Vec::new();
//     let mut get_token_amount_out_instruction_list: Vec<GetTokenAmountOutInstruction> = Vec::new();
//     let mut initial_buy_instruction_list: Vec<InitialBuyInstruction> = Vec::new();
//     let mut initialize_instruction_list: Vec<InitializeInstruction> = Vec::new();
//     let mut initialize_tax_splitter_instruction_list: Vec<InitializeTaxSplitterInstruction> = Vec::new();
//     let mut remove_pool_instruction_list: Vec<RemovePoolInstruction> = Vec::new();
//     let mut remove_stable_coins_instruction_list: Vec<RemoveStableCoinsInstruction> = Vec::new();
//     let mut sell_token_instruction_list: Vec<SellTokenInstruction> = Vec::new();
//     let mut set_bundle_buy_instruction_list: Vec<SetBundleBuyInstruction> = Vec::new();
//     let mut set_bundle_fee_instruction_list: Vec<SetBundleFeeInstruction> = Vec::new();
//     let mut set_fee_instruction_list: Vec<SetFeeInstruction> = Vec::new();
//     let mut set_fee_receiver_instruction_list: Vec<SetFeeReceiverInstruction> = Vec::new();
//     let mut set_require_raise_usd_instruction_list: Vec<SetRequireRaiseUsdInstruction> = Vec::new();
//     let mut set_routers_instruction_list: Vec<SetRoutersInstruction> = Vec::new();
//     let mut set_trading_fee_instruction_list: Vec<SetTradingFeeInstruction> = Vec::new();
//     let mut transfer_ownership_instruction_list: Vec<TransferOwnershipInstruction> = Vec::new();
//     let mut update_metadata_uri_instruction_list: Vec<UpdateMetadataUriInstruction> = Vec::new();
//     let mut withdraw_from_bundle_instruction_list: Vec<WithdrawFromBundleInstruction> = Vec::new();
//     blk.transactions().for_each(|transaction| {
//         // ------------- EVENTS -------------
//         let meta_wrapped = &transaction.meta;
//         let meta = meta_wrapped.as_ref().unwrap();
//         let programs_selector: ProgramsSelector = ProgramsSelector::new(&["*".to_string()]);
//         let log_contexts = LogContext::parse_logs_basic(&meta.log_messages, &programs_selector);
//         log_contexts
//             .iter()
//             .filter(|context| context.program_id == PROGRAM_ID)
//             .for_each(|context| {
//                 context.data_logs.iter().for_each(|data| {
//                     if let Ok(decoded) = BASE64_STANDARD.decode(data) {
//                         let slice_u8: &mut &[u8] = &mut &decoded[..];
//                         let slice_discriminator: [u8; 8] =
//                             slice_u8[0..8].try_into().expect("error");
//                         let static_discriminator_slice: &'static [u8] = Box::leak(Box::new(slice_discriminator));
//                         match static_discriminator_slice {
//                             idl::idl::program::events::Approval::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::Approval::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     approval_event_list.push(ApprovalEvent {
//                                         trx_hash: transaction.id(),
//                                         owner: event.owner.to_string(),
//                                         spender: event.spender.to_string(),
//                                         value: event.value as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::BundleDeposited::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::BundleDeposited::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     bundle_deposited_event_list.push(BundleDepositedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         depositor: event.depositor.to_string(),
//                                         amount: event.amount as u64,
//                                         total_deposits: event.total_deposits as u64,
//                                         deposited_token: event.deposited_token as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::BundleExecuted::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::BundleExecuted::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     bundle_executed_event_list.push(BundleExecutedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         executor: event.executor.to_string(),
//                                         total_deposits: event.total_deposits as u64,
//                                         tokens_received: event.tokens_received as u64,
//                                         executor_bonus: event.executor_bonus as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::BundleTokensClaimed::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::BundleTokensClaimed::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     bundle_tokens_claimed_event_list.push(BundleTokensClaimedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         claimer: event.claimer.to_string(),
//                                         tokens_claimed: event.tokens_claimed as u64,
//                                         deposit_amount: event.deposit_amount as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::BundleWithdrawn::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::BundleWithdrawn::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     bundle_withdrawn_event_list.push(BundleWithdrawnEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         withdrawer: event.withdrawer.to_string(),
//                                         amount: event.amount as u64,
//                                         remaining_deposits: event.remaining_deposits as u64,
//                                         withdrawn_token: event.withdrawn_token as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::Claim::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::Claim::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     claim_event_list.push(ClaimEvent {
//                                         trx_hash: transaction.id(),
//                                         token: event.token.to_string(),
//                                         claimers: event.claimers.into_iter().map(|claimers| Claimer {
// receiver: claimers.receiver.to_string(),amount: claimers.amount as u64,
// }).collect(),
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::ConfigInitialized::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::ConfigInitialized::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     config_initialized_event_list.push(ConfigInitializedEvent {
//                                         trx_hash: transaction.id(),
//                                         owner: event.owner.to_string(),
//                                         fee_receiver: event.fee_receiver.to_string(),
//                                         fee: event.fee,
//                                         trading_fee: event.trading_fee,
//                                         bundle_fee: event.bundle_fee,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::FeeUpdated::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::FeeUpdated::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     fee_updated_event_list.push(FeeUpdatedEvent {
//                                         trx_hash: transaction.id(),
//                                         fee_type: event.fee_type,
//                                         old_value: event.old_value,
//                                         new_value: event.new_value as u64,
//                                         updated_by: event.updated_by.to_string(),
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::InitialBuyExecuted::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::InitialBuyExecuted::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     initial_buy_executed_event_list.push(InitialBuyExecutedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         creator: event.creator.to_string(),
//                                         stable_amount: event.stable_amount as u64,
//                                         tokens_received: event.tokens_received as u64,
//                                         is_locked: event.is_locked,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::LockedTokensClaimed::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::LockedTokensClaimed::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     locked_tokens_claimed_event_list.push(LockedTokensClaimedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         claimer: event.claimer.to_string(),
//                                         amount: event.amount as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::OwnershipTransferred::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::OwnershipTransferred::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     ownership_transferred_event_list.push(OwnershipTransferredEvent {
//                                         trx_hash: transaction.id(),
//                                         old_owner: event.old_owner.to_string(),
//                                         new_owner: event.new_owner.to_string(),
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::PoolCompleted::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::PoolCompleted::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     pool_completed_event_list.push(PoolCompletedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         project_mint: event.project_mint.to_string(),
//                                         final_price: event.final_price as u64,
//                                         total_raised: event.total_raised as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::PoolCreated::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::PoolCreated::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     pool_created_event_list.push(PoolCreatedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         project_mint: event.project_mint.to_string(),
//                                         creator: event.creator.to_string(),
//                                         pair_token: event.pair_token.to_string(),
//                                         start_price: event.start_price as u64,
//                                         end_price: event.end_price as u64,
//                                         require_raise_usd: event.require_raise_usd as u64,
//                                         has_wallet_limits: event.has_wallet_limits,
//                                         use_raydium: event.use_raydium,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::PoolFinalized::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::PoolFinalized::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     pool_finalized_event_list.push(PoolFinalizedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         project_mint: event.project_mint.to_string(),
//                                         total_raised: event.total_raised as u64,
//                                         tokens_for_liquidity: event.tokens_for_liquidity,
//                                         stable_for_liquidity: event.stable_for_liquidity,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::PoolRemoved::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::PoolRemoved::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     pool_removed_event_list.push(PoolRemovedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         project_mint: event.project_mint.to_string(),
//                                         removed_by: event.removed_by.to_string(),
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::RaydiumPoolCreated::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::RaydiumPoolCreated::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     raydium_pool_created_event_list.push(RaydiumPoolCreatedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         project_mint: event.project_mint.to_string(),
//                                         raydium_pool_state: event.raydium_pool_state.to_string(),
//                                         raydium_lp_mint: event.raydium_lp_mint.to_string(),
//                                         initial_project_liquidity: event.initial_project_liquidity,
//                                         initial_stable_liquidity: event.initial_stable_liquidity,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::StableCoinsUpdated::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::StableCoinsUpdated::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     stable_coins_updated_event_list.push(StableCoinsUpdatedEvent {
//                                         trx_hash: transaction.id(),
//                                         action: event.action,
//                                         // coins: event.coins,
//                                         coins: event.coins.iter().map(|p| p.to_string()).collect(),
//                                         updated_by: event.updated_by.to_string(),
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::TokenBought::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::TokenBought::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     token_bought_event_list.push(TokenBoughtEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         buyer: event.buyer.to_string(),
//                                         recipient: event.recipient.to_string(),
//                                         stable_amount_in: event.stable_amount_in as u64,
//                                         project_tokens_out: event.project_tokens_out as u64,
//                                         is_locked: event.is_locked,
//                                         new_price: event.new_price as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::TokenSold::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::TokenSold::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     token_sold_event_list.push(TokenSoldEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         seller: event.seller.to_string(),
//                                         recipient: event.recipient.to_string(),
//                                         project_amount_in: event.project_amount_in as u64,
//                                         stable_amount_out: event.stable_amount_out as u64,
//                                         from_locked: event.from_locked,
//                                         new_price: event.new_price as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::TokensLocked::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::TokensLocked::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     tokens_locked_event_list.push(TokensLockedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         user: event.user.to_string(),
//                                         amount: event.amount as u64,
//                                         total_locked: event.total_locked as u64,
//                                     });
//                                 }
//                             }
//                             _ => {}
//                         }
//                     }
//                 });
//             });// ------------- INSTRUCTIONS -------------
//         transaction
//         .walk_instructions()
//         .into_iter()
//         .filter(|inst| inst.program_id().to_string() == PROGRAM_ID)
//         .for_each(|inst| {
//             let slice_u8: &[u8] = &inst.data()[..];
//             /*
//                 CPI events are contained inside the instruction data
//             */
//             if slice_u8.len() >= 16 {
//                 if &slice_u8[8..16] == idl::idl::program::events::Approval::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::Approval::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         approval_event_list.push(ApprovalEvent {
//                             trx_hash: transaction.id(),
//                             owner: event.owner.to_string(),
//                             spender: event.spender.to_string(),
//                             value: event.value as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::BundleDeposited::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::BundleDeposited::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         bundle_deposited_event_list.push(BundleDepositedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             depositor: event.depositor.to_string(),
//                             amount: event.amount as u64,
//                             total_deposits: event.total_deposits as u64,
//                             deposited_token: event.deposited_token as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::BundleExecuted::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::BundleExecuted::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         bundle_executed_event_list.push(BundleExecutedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             executor: event.executor.to_string(),
//                             total_deposits: event.total_deposits as u64,
//                             tokens_received: event.tokens_received as u64,
//                             executor_bonus: event.executor_bonus as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::BundleTokensClaimed::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::BundleTokensClaimed::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         bundle_tokens_claimed_event_list.push(BundleTokensClaimedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             claimer: event.claimer.to_string(),
//                             tokens_claimed: event.tokens_claimed as u64,
//                             deposit_amount: event.deposit_amount as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::BundleWithdrawn::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::BundleWithdrawn::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         bundle_withdrawn_event_list.push(BundleWithdrawnEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             withdrawer: event.withdrawer.to_string(),
//                             amount: event.amount as u64,
//                             remaining_deposits: event.remaining_deposits as u64,
//                             withdrawn_token: event.withdrawn_token as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::Claim::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::Claim::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         claim_event_list.push(ClaimEvent {
//                             trx_hash: transaction.id(),
//                             token: event.token.to_string(),
//                             claimers: event.claimers.into_iter().map(|claimers| Claimer {
// receiver: claimers.receiver.to_string(),amount: claimers.amount as u64,
// }).collect(),
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::ConfigInitialized::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::ConfigInitialized::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         config_initialized_event_list.push(ConfigInitializedEvent {
//                             trx_hash: transaction.id(),
//                             owner: event.owner.to_string(),
//                             fee_receiver: event.fee_receiver.to_string(),
//                             fee: event.fee,
//                             trading_fee: event.trading_fee,
//                             bundle_fee: event.bundle_fee,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::FeeUpdated::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::FeeUpdated::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         fee_updated_event_list.push(FeeUpdatedEvent {
//                             trx_hash: transaction.id(),
//                             fee_type: event.fee_type,
//                             old_value: event.old_value,
//                             new_value: event.new_value as u64,
//                             updated_by: event.updated_by.to_string(),
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::InitialBuyExecuted::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::InitialBuyExecuted::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         initial_buy_executed_event_list.push(InitialBuyExecutedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             creator: event.creator.to_string(),
//                             stable_amount: event.stable_amount as u64,
//                             tokens_received: event.tokens_received as u64,
//                             is_locked: event.is_locked,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::LockedTokensClaimed::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::LockedTokensClaimed::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         locked_tokens_claimed_event_list.push(LockedTokensClaimedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             claimer: event.claimer.to_string(),
//                             amount: event.amount as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::OwnershipTransferred::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::OwnershipTransferred::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         ownership_transferred_event_list.push(OwnershipTransferredEvent {
//                             trx_hash: transaction.id(),
//                             old_owner: event.old_owner.to_string(),
//                             new_owner: event.new_owner.to_string(),
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::PoolCompleted::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::PoolCompleted::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         pool_completed_event_list.push(PoolCompletedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             project_mint: event.project_mint.to_string(),
//                             final_price: event.final_price as u64,
//                             total_raised: event.total_raised as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::PoolCreated::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::PoolCreated::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         pool_created_event_list.push(PoolCreatedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             project_mint: event.project_mint.to_string(),
//                             creator: event.creator.to_string(),
//                             pair_token: event.pair_token.to_string(),
//                             start_price: event.start_price as u64,
//                             end_price: event.end_price as u64,
//                             require_raise_usd: event.require_raise_usd as u64,
//                             has_wallet_limits: event.has_wallet_limits,
//                             use_raydium: event.use_raydium,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::PoolFinalized::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::PoolFinalized::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         pool_finalized_event_list.push(PoolFinalizedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             project_mint: event.project_mint.to_string(),
//                             total_raised: event.total_raised as u64,
//                             tokens_for_liquidity: event.tokens_for_liquidity,
//                             stable_for_liquidity: event.stable_for_liquidity,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::PoolRemoved::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::PoolRemoved::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         pool_removed_event_list.push(PoolRemovedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             project_mint: event.project_mint.to_string(),
//                             removed_by: event.removed_by.to_string(),
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::RaydiumPoolCreated::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::RaydiumPoolCreated::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         raydium_pool_created_event_list.push(RaydiumPoolCreatedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             project_mint: event.project_mint.to_string(),
//                             raydium_pool_state: event.raydium_pool_state.to_string(),
//                             raydium_lp_mint: event.raydium_lp_mint.to_string(),
//                             initial_project_liquidity: event.initial_project_liquidity,
//                             initial_stable_liquidity: event.initial_stable_liquidity,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::StableCoinsUpdated::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::StableCoinsUpdated::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         stable_coins_updated_event_list.push(StableCoinsUpdatedEvent {
//                             trx_hash: transaction.id(),
//                             action: event.action,
//                             // coins: event.coins,
//                             coins: event.coins.iter().map(|p| p.to_string()).collect(),
//                             updated_by: event.updated_by.to_string(),
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::TokenBought::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::TokenBought::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         token_bought_event_list.push(TokenBoughtEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             buyer: event.buyer.to_string(),
//                             recipient: event.recipient.to_string(),
//                             stable_amount_in: event.stable_amount_in as u64,
//                             project_tokens_out: event.project_tokens_out as u64,
//                             is_locked: event.is_locked,
//                             new_price: event.new_price as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::TokenSold::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::TokenSold::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         token_sold_event_list.push(TokenSoldEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             seller: event.seller.to_string(),
//                             recipient: event.recipient.to_string(),
//                             project_amount_in: event.project_amount_in as u64,
//                             stable_amount_out: event.stable_amount_out as u64,
//                             from_locked: event.from_locked,
//                             new_price: event.new_price as u64,
//                         });
//                     }
//                 }
//                 if &slice_u8[8..16] == idl::idl::program::events::TokensLocked::DISCRIMINATOR {
//                     if let Ok(event) =
//                         idl::idl::program::events::TokensLocked::deserialize(
//                             &mut &slice_u8[16..],
//                         )
//                     {
//                         tokens_locked_event_list.push(TokensLockedEvent {
//                             trx_hash: transaction.id(),
//                             pool: event.pool.to_string(),
//                             user: event.user.to_string(),
//                             amount: event.amount as u64,
//                             total_locked: event.total_locked as u64,
//                         });
//                     }
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::AddStableCoins::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::AddStableCoins::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     add_stable_coins_instruction_list.push(AddStableCoinsInstruction {
//                         trx_hash: transaction.id(),
//                         // coins: instruction.coins,
//                         coins: instruction.coins.iter().map(|p| p.to_string()).collect(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_signer: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::BurnLpTokens::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::BurnLpTokens::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     burn_lp_tokens_instruction_list.push(BurnLpTokensInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool_acc: accts[1].to_string(),
//                         acct_raydium_lp_mint: accts[2].to_string(),
//                         acct_lp_token_account: accts[3].to_string(),
//                         acct_burn_authority: accts[4].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::BuyToken::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::BuyToken::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     buy_token_instruction_list.push(BuyTokenInstruction {
//                         trx_hash: transaction.id(),
//                         stable_amount_in: instruction.stable_amount_in as u64,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool_acc: accts[1].to_string(),
//                         acct_project_mint: accts[2].to_string(),
//                         acct_stable_mint: accts[3].to_string(),
//                         acct_sender: accts[4].to_string(),
//                         acct_wallet_balance: accts[5].to_string(),
//                         acct_sender_stable_ata: accts[6].to_string(),
//                         acct_recipient: accts[7].to_string(),
//                         acct_recipient_project_ata: accts[8].to_string(),
//                         acct_locked_tokens: accts[9].to_string(),
//                         acct_pool_stable_ata: accts[10].to_string(),
//                         acct_pool_project_ata: accts[11].to_string(),
//                         acct_fee_receiver: accts[12].to_string(),
//                         acct_fee_receiver_stable_ata: accts[13].to_string(),
//                         acct_tax_receiver: accts[14].to_string(),
//                         acct_tax_receiver_ata: accts[15].to_string(),
//                         acct_pool_authority: accts[16].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::ClaimLockedTokens::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::ClaimLockedTokens::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     claim_locked_tokens_instruction_list.push(ClaimLockedTokensInstruction {
//                         trx_hash: transaction.id(),
//                         acct_pool: accts[0].to_string(),
//                         acct_project_mint: accts[1].to_string(),
//                         acct_pool_authority: accts[2].to_string(),
//                         acct_pool_project_ata: accts[3].to_string(),
//                         acct_locked_tokens: accts[4].to_string(),
//                         acct_claimer: accts[5].to_string(),
//                         acct_claimer_project_ata: accts[6].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::ClaimToken::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::ClaimToken::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     claim_token_instruction_list.push(ClaimTokenInstruction {
//                         trx_hash: transaction.id(),
//                         acct_pool: accts[0].to_string(),
//                         acct_project_mint: accts[1].to_string(),
//                         acct_pool_authority: accts[2].to_string(),
//                         acct_bundle_project_ata: accts[3].to_string(),
//                         acct_deposit_rec: accts[4].to_string(),
//                         acct_bundle_pool: accts[5].to_string(),
//                         acct_claimer: accts[6].to_string(),
//                         acct_claimer_project_ata: accts[7].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::CloseConfig::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::CloseConfig::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     close_config_instruction_list.push(CloseConfigInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::CreatePrelaunch::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::CreatePrelaunch::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     create_prelaunch_instruction_list.push(CreatePrelaunchInstruction {
//                         trx_hash: transaction.id(),
//                         params: Some(Params {
// dex_router: instruction.params.dex_router.to_string(),name: instruction.params.name,symbol: instruction.params.symbol,buy_tax: instruction.params.buy_tax as u64,sell_tax: instruction.params.sell_tax as u64,tax_receiver: instruction.params.tax_receiver.to_string(),creator: instruction.params.creator.to_string(),creator_percentage: instruction.params.creator_percentage as u64,pair_token: instruction.params.pair_token.to_string(),start_price: instruction.params.start_price as u64,end_price: instruction.params.end_price as u64,min_deposit: instruction.params.min_deposit as u64,max_deposit: instruction.params.max_deposit as u64,url: instruction.params.url,raydium_fee_tier: instruction.params.raydium_fee_tier as u64,use_raydium: instruction.params.use_raydium,
// }),
//                         limit_params: Some(LimitParams {
// g_limit_period: instruction.limit_params.g_limit_period,g_limit_percent: instruction.limit_params.g_limit_percent,w_limit_period: instruction.limit_params.w_limit_period,w_limit_percent: instruction.limit_params.w_limit_percent,g_timestamp: instruction.limit_params.g_timestamp,g_price: instruction.limit_params.g_price as u64,
// }),
//                         acct_creator: accts[0].to_string(),
//                         acct_config_acc: accts[1].to_string(),
//                         acct_pool_acc: accts[2].to_string(),
//                         acct_pool_authority: accts[3].to_string(),
//                         acct_payer: accts[4].to_string(),
//                         acct_metadata_account: accts[5].to_string(),
//                         acct_creator_stable_account: accts[6].to_string(),
//                         acct_fee_receiver_account: accts[7].to_string(),
//                         acct_mint_account: accts[8].to_string(),
//                         acct_pool_project_ata: accts[9].to_string(),
//                         acct_pool_stable_ata: accts[10].to_string(),
//                         acct_stable_mint: accts[12].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::CreateRaydiumPool::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::CreateRaydiumPool::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     create_raydium_pool_instruction_list.push(CreateRaydiumPoolInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool_acc: accts[1].to_string(),
//                         acct_pool_authority: accts[2].to_string(),
//                         acct_pool_project_ata: accts[3].to_string(),
//                         acct_pool_stable_ata: accts[4].to_string(),
//                         acct_bundle_pool: accts[5].to_string(),
//                         acct_creator: accts[6].to_string(),
//                         acct_mint_account: accts[7].to_string(),
//                         acct_stable_mint: accts[8].to_string(),
//                         acct_raydium_program: accts[9].to_string(),
//                         acct_raydium_amm_config: accts[10].to_string(),
//                         acct_raydium_authority: accts[11].to_string(),
//                         acct_raydium_pool_state: accts[12].to_string(),
//                         acct_raydium_token_0_mint: accts[13].to_string(),
//                         acct_raydium_token_1_mint: accts[14].to_string(),
//                         acct_raydium_lp_mint: accts[15].to_string(),
//                         acct_raydium_creator_token_0: accts[16].to_string(),
//                         acct_raydium_creator_token_1: accts[17].to_string(),
//                         acct_raydium_creator_lp_token: accts[18].to_string(),
//                         acct_raydium_token_0_vault: accts[19].to_string(),
//                         acct_raydium_token_1_vault: accts[20].to_string(),
//                         acct_raydium_create_pool_fee: accts[21].to_string(),
//                         acct_raydium_observation_state: accts[22].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::DepositToBundle::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::DepositToBundle::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     deposit_to_bundle_instruction_list.push(DepositToBundleInstruction {
//                         trx_hash: transaction.id(),
//                         amount: instruction.amount,
//                         acct_pool_acc: accts[0].to_string(),
//                         acct_project_mint: accts[1].to_string(),
//                         acct_stable_mint: accts[2].to_string(),
//                         acct_bundle_deposit: accts[3].to_string(),
//                         acct_bundle_pool: accts[4].to_string(),
//                         acct_bundle_stable_ata: accts[5].to_string(),
//                         acct_bundle_project_ata: accts[6].to_string(),
//                         acct_depositor: accts[7].to_string(),
//                         acct_depositor_stable_ata: accts[8].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::ExecuteBundleBuy::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::ExecuteBundleBuy::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     execute_bundle_buy_instruction_list.push(ExecuteBundleBuyInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config: accts[0].to_string(),
//                         acct_pool: accts[1].to_string(),
//                         acct_bundle_pool: accts[2].to_string(),
//                         acct_bundle_stable_ata: accts[3].to_string(),
//                         acct_bundle_project_ata: accts[4].to_string(),
//                         acct_project_mint: accts[5].to_string(),
//                         acct_stable_mint: accts[6].to_string(),
//                         acct_executor_stable_ata: accts[7].to_string(),
//                         acct_executor_project_ata: accts[8].to_string(),
//                         acct_fee_receiver_stable_ata: accts[9].to_string(),
//                         acct_raydium_program: accts[10].to_string(),
//                         acct_raydium_pool_state: accts[11].to_string(),
//                         acct_raydium_amm_config: accts[12].to_string(),
//                         acct_raydium_token_0_vault: accts[13].to_string(),
//                         acct_raydium_token_1_vault: accts[14].to_string(),
//                         acct_raydium_observation_state: accts[15].to_string(),
//                         acct_raydium_authority: accts[16].to_string(),
//                         acct_executor: accts[17].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::FinalizePoolRaydium::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::FinalizePoolRaydium::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     finalize_pool_raydium_instruction_list.push(FinalizePoolRaydiumInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool_acc: accts[1].to_string(),
//                         acct_pool_authority: accts[2].to_string(),
//                         acct_pool_project_ata: accts[3].to_string(),
//                         acct_pool_stable_ata: accts[4].to_string(),
//                         acct_creator: accts[5].to_string(),
//                         acct_project_mint: accts[6].to_string(),
//                         acct_stable_mint: accts[7].to_string(),
//                         acct_creator_project_ata: accts[8].to_string(),
//                         acct_creator_stable_ata: accts[9].to_string(),
//                         acct_fee_receiver: accts[10].to_string(),
//                         acct_fee_receiver_project_ata: accts[11].to_string(),
//                         acct_fee_receiver_stable_ata: accts[12].to_string(),
//                         acct_payer: accts[13].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::GetTokenAmountIn::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::GetTokenAmountIn::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     get_token_amount_in_instruction_list.push(GetTokenAmountInInstruction {
//                         trx_hash: transaction.id(),
//                         token_in: instruction.token_in.to_string(),
//                         token_out: instruction.token_out.to_string(),
//                         amount_out: instruction.amount_out as u64,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool_in: accts[1].to_string(),
//                         acct_pool_out: accts[2].to_string(),
//                         acct_raydium_pool_state: accts[3].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::GetTokenAmountOut::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::GetTokenAmountOut::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     get_token_amount_out_instruction_list.push(GetTokenAmountOutInstruction {
//                         trx_hash: transaction.id(),
//                         token_in: instruction.token_in.to_string(),
//                         token_out: instruction.token_out.to_string(),
//                         amount_in: instruction.amount_in as u64,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool_in: accts[1].to_string(),
//                         acct_pool_out: accts[2].to_string(),
//                         acct_raydium_pool_state: accts[3].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::InitialBuy::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::InitialBuy::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     initial_buy_instruction_list.push(InitialBuyInstruction {
//                         trx_hash: transaction.id(),
//                         stable_amount_in: instruction.stable_amount_in as u64,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool: accts[1].to_string(),
//                         acct_creator: accts[2].to_string(),
//                         acct_creator_stable_ata: accts[3].to_string(),
//                         acct_creator_project_ata: accts[4].to_string(),
//                         acct_creator_locked_tokens: accts[5].to_string(),
//                         acct_wallet_balance: accts[6].to_string(),
//                         acct_pool_authority: accts[7].to_string(),
//                         acct_pool_stable_ata: accts[8].to_string(),
//                         acct_pool_project_ata: accts[9].to_string(),
//                         acct_project_mint: accts[10].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::Initialize::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::Initialize::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     initialize_instruction_list.push(InitializeInstruction {
//                         trx_hash: transaction.id(),
//                         fee_receiver: instruction.fee_receiver.to_string(),
//                         fee: instruction.fee,
//                         trading_fee: instruction.trading_fee,
//                         require_raise_usd: instruction.require_raise_usd as u64,
//                         // dex_routers: instruction.dex_routers,
//                         dex_routers: instruction.dex_routers.iter().map(|p| p.to_string()).collect(),
//                         bundle_fee: instruction.bundle_fee,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_signer: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::InitializeTaxSplitter::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::InitializeTaxSplitter::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     initialize_tax_splitter_instruction_list.push(InitializeTaxSplitterInstruction {
//                         trx_hash: transaction.id(),
//                         acct_tax_splitter: accts[0].to_string(),
//                         acct_config_acc: accts[1].to_string(),
//                         acct_payer: accts[2].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::RemovePool::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::RemovePool::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     remove_pool_instruction_list.push(RemovePoolInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool: accts[1].to_string(),
//                         acct_project_mint: accts[2].to_string(),
//                         acct_authority: accts[3].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::RemoveStableCoins::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::RemoveStableCoins::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     remove_stable_coins_instruction_list.push(RemoveStableCoinsInstruction {
//                         trx_hash: transaction.id(),
//                         coin: instruction.coin.to_string(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_signer: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SellToken::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SellToken::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     sell_token_instruction_list.push(SellTokenInstruction {
//                         trx_hash: transaction.id(),
//                         project_amount_in: instruction.project_amount_in as u64,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_pool_acc: accts[1].to_string(),
//                         acct_project_mint: accts[2].to_string(),
//                         acct_stable_mint: accts[3].to_string(),
//                         acct_sender: accts[4].to_string(),
//                         acct_sender_project_ata: accts[5].to_string(),
//                         acct_locked_tokens: accts[6].to_string(),
//                         acct_wallet_balance: accts[7].to_string(),
//                         acct_recipient: accts[8].to_string(),
//                         acct_recipient_stable_ata: accts[9].to_string(),
//                         acct_pool_project_ata: accts[10].to_string(),
//                         acct_pool_stable_ata: accts[11].to_string(),
//                         acct_fee_receiver_stable_ata: accts[12].to_string(),
//                         acct_fee_receiver: accts[13].to_string(),
//                         acct_tax_receiver: accts[14].to_string(),
//                         acct_tax_receiver_ata: accts[15].to_string(),
//                         acct_pool_authority: accts[16].to_string(),
//                         acct_raydium_program: accts[17].to_string(),
//                         acct_raydium_pool_state: accts[18].to_string(),
//                         acct_raydium_amm_config: accts[19].to_string(),
//                         acct_raydium_token_0_vault: accts[20].to_string(),
//                         acct_raydium_token_1_vault: accts[21].to_string(),
//                         acct_raydium_observation_state: accts[22].to_string(),
//                         acct_raydium_tick_array_0: accts[23].to_string(),
//                         acct_raydium_tick_array_1: accts[24].to_string(),
//                         acct_raydium_tick_array_2: accts[25].to_string(),
//                         acct_raydium_authority: accts[26].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SetBundleBuy::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SetBundleBuy::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     set_bundle_buy_instruction_list.push(SetBundleBuyInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_new_bundler: accts[1].to_string(),
//                         acct_owner: accts[2].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SetBundleFee::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SetBundleFee::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     set_bundle_fee_instruction_list.push(SetBundleFeeInstruction {
//                         trx_hash: transaction.id(),
//                         bundle_fee: instruction.bundle_fee,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SetFee::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SetFee::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     set_fee_instruction_list.push(SetFeeInstruction {
//                         trx_hash: transaction.id(),
//                         fee: instruction.fee,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SetFeeReceiver::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SetFeeReceiver::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     set_fee_receiver_instruction_list.push(SetFeeReceiverInstruction {
//                         trx_hash: transaction.id(),
//                         fee_receiver: instruction.fee_receiver.to_string(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SetRequireRaiseUsd::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SetRequireRaiseUsd::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     set_require_raise_usd_instruction_list.push(SetRequireRaiseUsdInstruction {
//                         trx_hash: transaction.id(),
//                         require_raise_usd: instruction.require_raise_usd as u64,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SetRouters::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SetRouters::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     set_routers_instruction_list.push(SetRoutersInstruction {
//                         trx_hash: transaction.id(),
//                         // routers: instruction.routers,
//                         routers: instruction.routers.iter().map(|p| p.to_string()).collect(),
//                         is_allowed: instruction.is_allowed,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::SetTradingFee::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::SetTradingFee::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     set_trading_fee_instruction_list.push(SetTradingFeeInstruction {
//                         trx_hash: transaction.id(),
//                         trading_fee: instruction.trading_fee,
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::TransferOwnership::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::TransferOwnership::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     transfer_ownership_instruction_list.push(TransferOwnershipInstruction {
//                         trx_hash: transaction.id(),
//                         acct_config_acc: accts[0].to_string(),
//                         acct_owner: accts[1].to_string(),
//                         acct_new_owner: accts[2].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::UpdateMetadataUri::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::UpdateMetadataUri::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     update_metadata_uri_instruction_list.push(UpdateMetadataUriInstruction {
//                         trx_hash: transaction.id(),
//                         uri: instruction.uri,
//                         acct_pool_acc: accts[0].to_string(),
//                         acct_project_mint: accts[1].to_string(),
//                         acct_creator: accts[2].to_string(),
//                     });
//                 }
//             }
//             if &slice_u8[0..8] == idl::idl::program::client::args::WithdrawFromBundle::DISCRIMINATOR {
//                 if let Ok(instruction) =
//                     idl::idl::program::client::args::WithdrawFromBundle::deserialize(&mut &slice_u8[8..])
//                 {
//                     let accts = inst.accounts();
//                     withdraw_from_bundle_instruction_list.push(WithdrawFromBundleInstruction {
//                         trx_hash: transaction.id(),
//                         acct_pool: accts[0].to_string(),
//                         acct_project_mint: accts[1].to_string(),
//                         acct_stable_mint: accts[2].to_string(),
//                         acct_deposit_rec: accts[3].to_string(),
//                         acct_bundle_pool: accts[4].to_string(),
//                         acct_bundle_stable_ata: accts[5].to_string(),
//                         acct_withdrawer: accts[6].to_string(),
//                         acct_withdrawer_stable_ata: accts[7].to_string(),
//                     });
//                 }
//             }
//         });
//     });

//     let mut tables = Tables::new();

//     for event in approval_event_list {
//         tables.create_row("approval_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("owner", event.owner)
//             .set("spender", event.spender)
//             .set("value", event.value);
//     }

//     for event in bundle_deposited_event_list {
//         tables.create_row("bundle_deposited_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("depositor", event.depositor)
//             .set("amount", event.amount)
//             .set("total_deposits", event.total_deposits)
//             .set("deposited_token", event.deposited_token);
//     }

//     for event in bundle_executed_event_list {
//         tables.create_row("bundle_executed_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("executor", event.executor)
//             .set("total_deposits", event.total_deposits)
//             .set("tokens_received", event.tokens_received)
//             .set("executor_bonus", event.executor_bonus);
//     }

//     for event in bundle_tokens_claimed_event_list {
//         tables.create_row("bundle_tokens_claimed_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("claimer", event.claimer)
//             .set("tokens_claimed", event.tokens_claimed)
//             .set("deposit_amount", event.deposit_amount);
//     }

//     for event in bundle_withdrawn_event_list {
//         tables.create_row("bundle_withdrawn_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("withdrawer", event.withdrawer)
//             .set("amount", event.amount)
//             .set("remaining_deposits", event.remaining_deposits)
//             .set("withdrawn_token", event.withdrawn_token);
//     }

//     for event in claim_event_list {
//         tables.create_row("claim_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("token", event.token)
//             .set("claimers", serde_json::to_string(&event.claimers.iter().map(|c| serde_json::json!({"receiver": c.receiver.clone(), "amount": c.amount})).collect::<Vec<_>>()).unwrap());
//     }

//     for event in config_initialized_event_list {
//         tables.create_row("config_initialized_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("owner", event.owner)
//             .set("fee_receiver", event.fee_receiver)
//             .set("fee", event.fee)
//             .set("trading_fee", event.trading_fee)
//             .set("bundle_fee", event.bundle_fee);
//     }

//     for event in fee_updated_event_list {
//         tables.create_row("fee_updated_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("fee_type", event.fee_type)
//             .set("old_value", event.old_value)
//             .set("new_value", event.new_value)
//             .set("updated_by", event.updated_by);
//     }

//     for event in initial_buy_executed_event_list {
//         tables.create_row("initial_buy_executed_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("creator", event.creator)
//             .set("stable_amount", event.stable_amount)
//             .set("tokens_received", event.tokens_received)
//             .set("is_locked", event.is_locked);
//     }

//     for event in locked_tokens_claimed_event_list {
//         tables.create_row("locked_tokens_claimed_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("claimer", event.claimer)
//             .set("amount", event.amount);
//     }

//     for event in ownership_transferred_event_list {
//         tables.create_row("ownership_transferred_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("old_owner", event.old_owner)
//             .set("new_owner", event.new_owner);
//     }

//     for event in pool_completed_event_list {
//         tables.create_row("pool_completed_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("project_mint", event.project_mint)
//             .set("final_price", event.final_price)
//             .set("total_raised", event.total_raised);
//     }

//     for event in pool_created_event_list {
//         tables.create_row("pool_created_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("project_mint", event.project_mint)
//             .set("creator", event.creator)
//             .set("pair_token", event.pair_token)
//             .set("start_price", event.start_price)
//             .set("end_price", event.end_price)
//             .set("require_raise_usd", event.require_raise_usd)
//             .set("has_wallet_limits", event.has_wallet_limits)
//             .set("use_raydium", event.use_raydium);
//     }

//     for event in pool_finalized_event_list {
//         tables.create_row("pool_finalized_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("project_mint", event.project_mint)
//             .set("total_raised", event.total_raised)
//             .set("tokens_for_liquidity", event.tokens_for_liquidity)
//             .set("stable_for_liquidity", event.stable_for_liquidity);
//     }

//     for event in pool_removed_event_list {
//         tables.create_row("pool_removed_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("project_mint", event.project_mint)
//             .set("removed_by", event.removed_by);
//     }

//     for event in raydium_pool_created_event_list {
//         tables.create_row("raydium_pool_created_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("project_mint", event.project_mint)
//             .set("raydium_pool_state", event.raydium_pool_state)
//             .set("raydium_lp_mint", event.raydium_lp_mint)
//             .set("initial_project_liquidity", event.initial_project_liquidity)
//             .set("initial_stable_liquidity", event.initial_stable_liquidity);
//     }

//     for event in stable_coins_updated_event_list {
//         tables.create_row("stable_coins_updated_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("action", event.action)
//             .set("coins", serde_json::to_string(&event.coins).unwrap())
//             .set("updated_by", event.updated_by);
//     }

//     for event in token_bought_event_list {
//         tables.create_row("token_bought_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("buyer", event.buyer)
//             .set("recipient", event.recipient)
//             .set("stable_amount_in", event.stable_amount_in)
//             .set("project_tokens_out", event.project_tokens_out)
//             .set("is_locked", event.is_locked)
//             .set("new_price", event.new_price);
//     }

//     for event in token_sold_event_list {
//         tables.create_row("token_sold_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("seller", event.seller)
//             .set("recipient", event.recipient)
//             .set("project_amount_in", event.project_amount_in)
//             .set("stable_amount_out", event.stable_amount_out)
//             .set("from_locked", event.from_locked)
//             .set("new_price", event.new_price);
//     }

//     for event in tokens_locked_event_list {
//         tables.create_row("tokens_locked_events", event.trx_hash.clone())
//             .set("trx_hash", event.trx_hash)
//             .set("pool", event.pool)
//             .set("user", event.user)
//             .set("amount", event.amount)
//             .set("total_locked", event.total_locked);
//     }

//     for instr in add_stable_coins_instruction_list {
//         tables.create_row("add_stable_coins_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("coins", serde_json::to_string(&instr.coins).unwrap())
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_signer", instr.acct_signer);
//     }

//     for instr in burn_lp_tokens_instruction_list {
//         tables.create_row("burn_lp_tokens_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool_acc", instr.acct_pool_acc)
//             .set("acct_raydium_lp_mint", instr.acct_raydium_lp_mint)
//             .set("acct_lp_token_account", instr.acct_lp_token_account)
//             .set("acct_burn_authority", instr.acct_burn_authority);
//     }

//     for instr in buy_token_instruction_list {
//         tables.create_row("buy_token_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("stable_amount_in", instr.stable_amount_in)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool_acc", instr.acct_pool_acc)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_stable_mint", instr.acct_stable_mint)
//             .set("acct_sender", instr.acct_sender)
//             .set("acct_wallet_balance", instr.acct_wallet_balance)
//             .set("acct_sender_stable_ata", instr.acct_sender_stable_ata)
//             .set("acct_recipient", instr.acct_recipient)
//             .set("acct_recipient_project_ata", instr.acct_recipient_project_ata)
//             .set("acct_locked_tokens", instr.acct_locked_tokens)
//             .set("acct_pool_stable_ata", instr.acct_pool_stable_ata)
//             .set("acct_pool_project_ata", instr.acct_pool_project_ata)
//             .set("acct_fee_receiver", instr.acct_fee_receiver)
//             .set("acct_fee_receiver_stable_ata", instr.acct_fee_receiver_stable_ata)
//             .set("acct_tax_receiver", instr.acct_tax_receiver)
//             .set("acct_tax_receiver_ata", instr.acct_tax_receiver_ata)
//             .set("acct_pool_authority", instr.acct_pool_authority);
//     }

//     for instr in claim_locked_tokens_instruction_list {
//         tables.create_row("claim_locked_tokens_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_pool", instr.acct_pool)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_pool_authority", instr.acct_pool_authority)
//             .set("acct_pool_project_ata", instr.acct_pool_project_ata)
//             .set("acct_locked_tokens", instr.acct_locked_tokens)
//             .set("acct_claimer", instr.acct_claimer)
//             .set("acct_claimer_project_ata", instr.acct_claimer_project_ata);
//     }

//     for instr in claim_token_instruction_list {
//         tables.create_row("claim_token_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_pool", instr.acct_pool)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_pool_authority", instr.acct_pool_authority)
//             .set("acct_bundle_project_ata", instr.acct_bundle_project_ata)
//             .set("acct_deposit_rec", instr.acct_deposit_rec)
//             .set("acct_bundle_pool", instr.acct_bundle_pool)
//             .set("acct_claimer", instr.acct_claimer)
//             .set("acct_claimer_project_ata", instr.acct_claimer_project_ata);
//     }

//     for instr in close_config_instruction_list {
//         tables.create_row("close_config_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in create_prelaunch_instruction_list {
//         if let Some(params) = instr.params {
//             if let Some(limit_params) = instr.limit_params {
//                 tables.create_row("create_prelaunch_instructions", instr.trx_hash.clone())
//                     .set("trx_hash", instr.trx_hash)
//                     .set("params_dex_router", params.dex_router)
//                     .set("params_name", params.name)
//                     .set("params_symbol", params.symbol)
//                     .set("params_buy_tax", params.buy_tax)
//                     .set("params_sell_tax", params.sell_tax)
//                     .set("params_tax_receiver", params.tax_receiver)
//                     .set("params_creator", params.creator)
//                     .set("params_creator_percentage", params.creator_percentage)
//                     .set("params_pair_token", params.pair_token)
//                     .set("params_start_price", params.start_price)
//                     .set("params_end_price", params.end_price)
//                     .set("params_min_deposit", params.min_deposit)
//                     .set("params_max_deposit", params.max_deposit)
//                     .set("params_url", params.url)
//                     .set("params_raydium_fee_tier", params.raydium_fee_tier)
//                     .set("params_use_raydium", params.use_raydium)
//                     .set("limit_params_g_limit_period", limit_params.g_limit_period)
//                     .set("limit_params_g_limit_percent", limit_params.g_limit_percent)
//                     .set("limit_params_w_limit_period", limit_params.w_limit_period)
//                     .set("limit_params_w_limit_percent", limit_params.w_limit_percent)
//                     .set("limit_params_g_timestamp", limit_params.g_timestamp)
//                     .set("limit_params_g_price", limit_params.g_price)
//                     .set("acct_creator", instr.acct_creator)
//                     .set("acct_config_acc", instr.acct_config_acc)
//                     .set("acct_pool_acc", instr.acct_pool_acc)
//                     .set("acct_pool_authority", instr.acct_pool_authority)
//                     .set("acct_payer", instr.acct_payer)
//                     .set("acct_metadata_account", instr.acct_metadata_account)
//                     .set("acct_creator_stable_account", instr.acct_creator_stable_account)
//                     .set("acct_fee_receiver_account", instr.acct_fee_receiver_account)
//                     .set("acct_mint_account", instr.acct_mint_account)
//                     .set("acct_pool_project_ata", instr.acct_pool_project_ata)
//                     .set("acct_pool_stable_ata", instr.acct_pool_stable_ata)
//                     .set("acct_stable_mint", instr.acct_stable_mint);
//             }
//         }
//     }

//     for instr in create_raydium_pool_instruction_list {
//         tables.create_row("create_raydium_pool_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool_acc", instr.acct_pool_acc)
//             .set("acct_pool_authority", instr.acct_pool_authority)
//             .set("acct_pool_project_ata", instr.acct_pool_project_ata)
//             .set("acct_pool_stable_ata", instr.acct_pool_stable_ata)
//             .set("acct_bundle_pool", instr.acct_bundle_pool)
//             .set("acct_creator", instr.acct_creator)
//             .set("acct_mint_account", instr.acct_mint_account)
//             .set("acct_stable_mint", instr.acct_stable_mint)
//             .set("acct_raydium_program", instr.acct_raydium_program)
//             .set("acct_raydium_amm_config", instr.acct_raydium_amm_config)
//             .set("acct_raydium_authority", instr.acct_raydium_authority)
//             .set("acct_raydium_pool_state", instr.acct_raydium_pool_state)
//             .set("acct_raydium_token_0_mint", instr.acct_raydium_token_0_mint)
//             .set("acct_raydium_token_1_mint", instr.acct_raydium_token_1_mint)
//             .set("acct_raydium_lp_mint", instr.acct_raydium_lp_mint)
//             .set("acct_raydium_creator_token_0", instr.acct_raydium_creator_token_0)
//             .set("acct_raydium_creator_token_1", instr.acct_raydium_creator_token_1)
//             .set("acct_raydium_creator_lp_token", instr.acct_raydium_creator_lp_token)
//             .set("acct_raydium_token_0_vault", instr.acct_raydium_token_0_vault)
//             .set("acct_raydium_token_1_vault", instr.acct_raydium_token_1_vault)
//             .set("acct_raydium_create_pool_fee", instr.acct_raydium_create_pool_fee)
//             .set("acct_raydium_observation_state", instr.acct_raydium_observation_state);
//     }

//     for instr in deposit_to_bundle_instruction_list {
//         tables.create_row("deposit_to_bundle_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("amount", instr.amount)
//             .set("acct_pool_acc", instr.acct_pool_acc)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_stable_mint", instr.acct_stable_mint)
//             .set("acct_bundle_deposit", instr.acct_bundle_deposit)
//             .set("acct_bundle_pool", instr.acct_bundle_pool)
//             .set("acct_bundle_stable_ata", instr.acct_bundle_stable_ata)
//             .set("acct_bundle_project_ata", instr.acct_bundle_project_ata)
//             .set("acct_depositor", instr.acct_depositor)
//             .set("acct_depositor_stable_ata", instr.acct_depositor_stable_ata);
//     }

//     for instr in execute_bundle_buy_instruction_list {
//         tables.create_row("execute_bundle_buy_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config", instr.acct_config)
//             .set("acct_pool", instr.acct_pool)
//             .set("acct_bundle_pool", instr.acct_bundle_pool)
//             .set("acct_bundle_stable_ata", instr.acct_bundle_stable_ata)
//             .set("acct_bundle_project_ata", instr.acct_bundle_project_ata)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_stable_mint", instr.acct_stable_mint)
//             .set("acct_executor_stable_ata", instr.acct_executor_stable_ata)
//             .set("acct_executor_project_ata", instr.acct_executor_project_ata)
//             .set("acct_fee_receiver_stable_ata", instr.acct_fee_receiver_stable_ata)
//             .set("acct_raydium_program", instr.acct_raydium_program)
//             .set("acct_raydium_pool_state", instr.acct_raydium_pool_state)
//             .set("acct_raydium_amm_config", instr.acct_raydium_amm_config)
//             .set("acct_raydium_token_0_vault", instr.acct_raydium_token_0_vault)
//             .set("acct_raydium_token_1_vault", instr.acct_raydium_token_1_vault)
//             .set("acct_raydium_observation_state", instr.acct_raydium_observation_state)
//             .set("acct_raydium_authority", instr.acct_raydium_authority)
//             .set("acct_executor", instr.acct_executor);
//     }

//     for instr in finalize_pool_raydium_instruction_list {
//         tables.create_row("finalize_pool_raydium_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool_acc", instr.acct_pool_acc)
//             .set("acct_pool_authority", instr.acct_pool_authority)
//             .set("acct_pool_project_ata", instr.acct_pool_project_ata)
//             .set("acct_pool_stable_ata", instr.acct_pool_stable_ata)
//             .set("acct_creator", instr.acct_creator)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_stable_mint", instr.acct_stable_mint)
//             .set("acct_creator_project_ata", instr.acct_creator_project_ata)
//             .set("acct_creator_stable_ata", instr.acct_creator_stable_ata)
//             .set("acct_fee_receiver", instr.acct_fee_receiver)
//             .set("acct_fee_receiver_project_ata", instr.acct_fee_receiver_project_ata)
//             .set("acct_fee_receiver_stable_ata", instr.acct_fee_receiver_stable_ata)
//             .set("acct_payer", instr.acct_payer);
//     }

//     for instr in get_token_amount_in_instruction_list {
//         tables.create_row("get_token_amount_in_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("token_in", instr.token_in)
//             .set("token_out", instr.token_out)
//             .set("amount_out", instr.amount_out)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool_in", instr.acct_pool_in)
//             .set("acct_pool_out", instr.acct_pool_out)
//             .set("acct_raydium_pool_state", instr.acct_raydium_pool_state);
//     }

//     for instr in get_token_amount_out_instruction_list {
//         tables.create_row("get_token_amount_out_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("token_in", instr.token_in)
//             .set("token_out", instr.token_out)
//             .set("amount_in", instr.amount_in)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool_in", instr.acct_pool_in)
//             .set("acct_pool_out", instr.acct_pool_out)
//             .set("acct_raydium_pool_state", instr.acct_raydium_pool_state);
//     }

//     for instr in initial_buy_instruction_list {
//         tables.create_row("initial_buy_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("stable_amount_in", instr.stable_amount_in)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool", instr.acct_pool)
//             .set("acct_creator", instr.acct_creator)
//             .set("acct_creator_stable_ata", instr.acct_creator_stable_ata)
//             .set("acct_creator_project_ata", instr.acct_creator_project_ata)
//             .set("acct_creator_locked_tokens", instr.acct_creator_locked_tokens)
//             .set("acct_wallet_balance", instr.acct_wallet_balance)
//             .set("acct_pool_authority", instr.acct_pool_authority)
//             .set("acct_pool_stable_ata", instr.acct_pool_stable_ata)
//             .set("acct_pool_project_ata", instr.acct_pool_project_ata)
//             .set("acct_project_mint", instr.acct_project_mint);
//     }

//     for instr in initialize_instruction_list {
//         tables.create_row("initialize_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("fee_receiver", instr.fee_receiver)
//             .set("fee", instr.fee)
//             .set("trading_fee", instr.trading_fee)
//             .set("require_raise_usd", instr.require_raise_usd)
//             .set("dex_routers", serde_json::to_string(&instr.dex_routers).unwrap())
//             .set("bundle_fee", instr.bundle_fee)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_signer", instr.acct_signer);
//     }

//     for instr in initialize_tax_splitter_instruction_list {
//         tables.create_row("initialize_tax_splitter_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_tax_splitter", instr.acct_tax_splitter)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_payer", instr.acct_payer);
//     }

//     for instr in remove_pool_instruction_list {
//         tables.create_row("remove_pool_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool", instr.acct_pool)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_authority", instr.acct_authority);
//     }

//     for instr in remove_stable_coins_instruction_list {
//         tables.create_row("remove_stable_coins_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("coin", instr.coin)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_signer", instr.acct_signer);
//     }

//     for instr in sell_token_instruction_list {
//         tables.create_row("sell_token_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("project_amount_in", instr.project_amount_in)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_pool_acc", instr.acct_pool_acc)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_stable_mint", instr.acct_stable_mint)
//             .set("acct_sender", instr.acct_sender)
//             .set("acct_sender_project_ata", instr.acct_sender_project_ata)
//             .set("acct_locked_tokens", instr.acct_locked_tokens)
//             .set("acct_wallet_balance", instr.acct_wallet_balance)
//             .set("acct_recipient", instr.acct_recipient)
//             .set("acct_recipient_stable_ata", instr.acct_recipient_stable_ata)
//             .set("acct_pool_project_ata", instr.acct_pool_project_ata)
//             .set("acct_pool_stable_ata", instr.acct_pool_stable_ata)
//             .set("acct_fee_receiver_stable_ata", instr.acct_fee_receiver_stable_ata)
//             .set("acct_fee_receiver", instr.acct_fee_receiver)
//             .set("acct_tax_receiver", instr.acct_tax_receiver)
//             .set("acct_tax_receiver_ata", instr.acct_tax_receiver_ata)
//             .set("acct_pool_authority", instr.acct_pool_authority)
//             .set("acct_raydium_program", instr.acct_raydium_program)
//             .set("acct_raydium_pool_state", instr.acct_raydium_pool_state)
//             .set("acct_raydium_amm_config", instr.acct_raydium_amm_config)
//             .set("acct_raydium_token_0_vault", instr.acct_raydium_token_0_vault)
//             .set("acct_raydium_token_1_vault", instr.acct_raydium_token_1_vault)
//             .set("acct_raydium_observation_state", instr.acct_raydium_observation_state)
//             .set("acct_raydium_tick_array_0", instr.acct_raydium_tick_array_0)
//             .set("acct_raydium_tick_array_1", instr.acct_raydium_tick_array_1)
//             .set("acct_raydium_tick_array_2", instr.acct_raydium_tick_array_2)
//             .set("acct_raydium_authority", instr.acct_raydium_authority);
//     }

//     for instr in set_bundle_buy_instruction_list {
//         tables.create_row("set_bundle_buy_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_new_bundler", instr.acct_new_bundler)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in set_bundle_fee_instruction_list {
//         tables.create_row("set_bundle_fee_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("bundle_fee", instr.bundle_fee)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in set_fee_instruction_list {
//         tables.create_row("set_fee_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("fee", instr.fee)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in set_fee_receiver_instruction_list {
//         tables.create_row("set_fee_receiver_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("fee_receiver", instr.fee_receiver)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in set_require_raise_usd_instruction_list {
//         tables.create_row("set_require_raise_usd_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("require_raise_usd", instr.require_raise_usd)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in set_routers_instruction_list {
//         tables.create_row("set_routers_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("routers", serde_json::to_string(&instr.routers).unwrap())
//             .set("is_allowed", instr.is_allowed)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in set_trading_fee_instruction_list {
//         tables.create_row("set_trading_fee_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("trading_fee", instr.trading_fee)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner);
//     }

//     for instr in transfer_ownership_instruction_list {
//         tables.create_row("transfer_ownership_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_config_acc", instr.acct_config_acc)
//             .set("acct_owner", instr.acct_owner)
//             .set("acct_new_owner", instr.acct_new_owner);
//     }

//     for instr in update_metadata_uri_instruction_list {
//         tables.create_row("update_metadata_uri_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("uri", instr.uri)
//             .set("acct_pool_acc", instr.acct_pool_acc)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_creator", instr.acct_creator);
//     }

//     for instr in withdraw_from_bundle_instruction_list {
//         tables.create_row("withdraw_from_bundle_instructions", instr.trx_hash.clone())
//             .set("trx_hash", instr.trx_hash)
//             .set("acct_pool", instr.acct_pool)
//             .set("acct_project_mint", instr.acct_project_mint)
//             .set("acct_stable_mint", instr.acct_stable_mint)
//             .set("acct_deposit_rec", instr.acct_deposit_rec)
//             .set("acct_bundle_pool", instr.acct_bundle_pool)
//             .set("acct_bundle_stable_ata", instr.acct_bundle_stable_ata)
//             .set("acct_withdrawer", instr.acct_withdrawer)
//             .set("acct_withdrawer_stable_ata", instr.acct_withdrawer_stable_ata);
//     }

//     Ok(tables.to_database_changes())
// }
























// mod idl;
// mod pb;
// use anchor_lang::AnchorDeserialize;
// use anchor_lang::Discriminator;
// use base64::prelude::*;
// use pb::substreams::v1::program::InitialBuyExecutedEvent;
// use pb::substreams::v1::program::PoolCreatedEvent;
// use pb::substreams::v1::program::TokenBoughtEvent;
// use pb::substreams::v1::program::TokenSoldEvent;
// use sologger_log_context::programs_selector::ProgramsSelector;
// use sologger_log_context::sologger_log_context::LogContext;
// use substreams_solana::pb::sf::solana::r#type::v1::Block;
// use substreams_database_change::{pb::database::DatabaseChanges, tables::Tables};

// const PROGRAM_ID: &str = "H4fMREF6NGnuMTn4RMhaD6xmhxq89TNi3TZxgf6fnBjJ";

// #[substreams::handlers::map]
// fn db_out(blk: Block) -> Result<DatabaseChanges, substreams::errors::Error> {
//     let mut initial_buy_executed_event_list: Vec<InitialBuyExecutedEvent> = Vec::new();
//     let mut pool_created_event_list: Vec<PoolCreatedEvent> = Vec::new();
//     let mut token_bought_event_list: Vec<TokenBoughtEvent> = Vec::new();
//     let mut token_sold_event_list: Vec<TokenSoldEvent> = Vec::new();
//     let mut global_ordinal: u64 = 0;
    
//     blk.transactions().for_each(|transaction| {
//         // ------------- EVENTS -------------
//         let meta_wrapped = &transaction.meta;
//         let meta = meta_wrapped.as_ref().unwrap();
//         let programs_selector: ProgramsSelector = ProgramsSelector::new(&["*".to_string()]);
//         let log_contexts = LogContext::parse_logs_basic(&meta.log_messages, &programs_selector);
        
//         log_contexts
//             .iter()
//             .filter(|context| context.program_id == PROGRAM_ID)
//             .for_each(|context| {
//                 context.data_logs.iter().for_each(|data| {
//                     if let Ok(decoded) = BASE64_STANDARD.decode(data) {
//                         let slice_u8: &mut &[u8] = &mut &decoded[..];
//                         let slice_discriminator: [u8; 8] =
//                             slice_u8[0..8].try_into().expect("error");
//                         let static_discriminator_slice: &'static [u8] = Box::leak(Box::new(slice_discriminator));
                        
//                         match static_discriminator_slice {
//                             idl::idl::program::events::InitialBuyExecuted::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::InitialBuyExecuted::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     initial_buy_executed_event_list.push(InitialBuyExecutedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         creator: event.creator.to_string(),
//                                         stable_amount: event.stable_amount as u64,
//                                         tokens_received: event.tokens_received as u64,
//                                         is_locked: event.is_locked,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::PoolCreated::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::PoolCreated::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     pool_created_event_list.push(PoolCreatedEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         project_mint: event.project_mint.to_string(),
//                                         creator: event.creator.to_string(),
//                                         pair_token: event.pair_token.to_string(),
//                                         start_price: event.start_price as u64,
//                                         end_price: event.end_price as u64,
//                                         require_raise_usd: event.require_raise_usd as u64,
//                                         has_wallet_limits: event.has_wallet_limits,
//                                         use_raydium: event.use_raydium,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::TokenBought::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::TokenBought::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     token_bought_event_list.push(TokenBoughtEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         buyer: event.buyer.to_string(),
//                                         recipient: event.recipient.to_string(),
//                                         stable_amount_in: event.stable_amount_in as u64,
//                                         project_tokens_out: event.project_tokens_out as u64,
//                                         is_locked: event.is_locked,
//                                         new_price: event.new_price as u64,
//                                     });
//                                 }
//                             }
//                             idl::idl::program::events::TokenSold::DISCRIMINATOR => {
//                                 if let Ok(event) =
//                                     idl::idl::program::events::TokenSold::deserialize(
//                                         &mut &slice_u8[8..],
//                                     )
//                                 {
//                                     token_sold_event_list.push(TokenSoldEvent {
//                                         trx_hash: transaction.id(),
//                                         pool: event.pool.to_string(),
//                                         seller: event.seller.to_string(),
//                                         recipient: event.recipient.to_string(),
//                                         project_amount_in: event.project_amount_in as u64,
//                                         stable_amount_out: event.stable_amount_out as u64,
//                                         from_locked: event.from_locked,
//                                         new_price: event.new_price as u64,
//                                     });
//                                 }
//                             }
//                             _ => {}
//                         }
//                     }
//                 });
//             });
            
//         // Check for CPI events in instruction data
//         transaction
//             .walk_instructions()
//             .into_iter()
//             .filter(|inst| inst.program_id().to_string() == PROGRAM_ID)
//             .for_each(|inst| {
//                 let slice_u8: &[u8] = &inst.data()[..];
                
//                 if slice_u8.len() >= 16 {
//                     if &slice_u8[8..16] == idl::idl::program::events::InitialBuyExecuted::DISCRIMINATOR {
//                         if let Ok(event) =
//                             idl::idl::program::events::InitialBuyExecuted::deserialize(
//                                 &mut &slice_u8[16..],
//                             )
//                         {
//                             initial_buy_executed_event_list.push(InitialBuyExecutedEvent {
//                                 trx_hash: transaction.id(),
//                                 pool: event.pool.to_string(),
//                                 creator: event.creator.to_string(),
//                                 stable_amount: event.stable_amount as u64,
//                                 tokens_received: event.tokens_received as u64,
//                                 is_locked: event.is_locked,
//                             });
//                         }
//                     }
//                     if &slice_u8[8..16] == idl::idl::program::events::PoolCreated::DISCRIMINATOR {
//                         if let Ok(event) =
//                             idl::idl::program::events::PoolCreated::deserialize(
//                                 &mut &slice_u8[16..],
//                             )
//                         {
//                             pool_created_event_list.push(PoolCreatedEvent {
//                                 trx_hash: transaction.id(),
//                                 pool: event.pool.to_string(),
//                                 project_mint: event.project_mint.to_string(),
//                                 creator: event.creator.to_string(),
//                                 pair_token: event.pair_token.to_string(),
//                                 start_price: event.start_price as u64,
//                                 end_price: event.end_price as u64,
//                                 require_raise_usd: event.require_raise_usd as u64,
//                                 has_wallet_limits: event.has_wallet_limits,
//                                 use_raydium: event.use_raydium,
//                             });
//                         }
//                     }
//                     if &slice_u8[8..16] == idl::idl::program::events::TokenBought::DISCRIMINATOR {
//                         if let Ok(event) =
//                             idl::idl::program::events::TokenBought::deserialize(
//                                 &mut &slice_u8[16..],
//                             )
//                         {
//                             token_bought_event_list.push(TokenBoughtEvent {
//                                 trx_hash: transaction.id(),
//                                 pool: event.pool.to_string(),
//                                 buyer: event.buyer.to_string(),
//                                 recipient: event.recipient.to_string(),
//                                 stable_amount_in: event.stable_amount_in as u64,
//                                 project_tokens_out: event.project_tokens_out as u64,
//                                 is_locked: event.is_locked,
//                                 new_price: event.new_price as u64,
//                             });
//                         }
//                     }
//                     if &slice_u8[8..16] == idl::idl::program::events::TokenSold::DISCRIMINATOR {
//                         if let Ok(event) =
//                             idl::idl::program::events::TokenSold::deserialize(
//                                 &mut &slice_u8[16..],
//                             )
//                         {
//                             token_sold_event_list.push(TokenSoldEvent {
//                                 trx_hash: transaction.id(),
//                                 pool: event.pool.to_string(),
//                                 seller: event.seller.to_string(),
//                                 recipient: event.recipient.to_string(),
//                                 project_amount_in: event.project_amount_in as u64,
//                                 stable_amount_out: event.stable_amount_out as u64,
//                                 from_locked: event.from_locked,
//                                 new_price: event.new_price as u64,
//                             });
//                         }
//                     }
//                 }
//             });
//     });

//     let mut tables = Tables::new();

//     for event in initial_buy_executed_event_list {
//         global_ordinal += 1;
//         tables.create_row("initial_buy_executed_events", format!("{}:{}", event.trx_hash, global_ordinal))
//             .set("trx_hash", event.trx_hash)
//             .set("ordinal", global_ordinal)
//             .set("pool", event.pool)
//             .set("creator", event.creator)
//             .set("stable_amount", event.stable_amount)
//             .set("tokens_received", event.tokens_received)
//             .set("is_locked", event.is_locked);
//     }

//     for event in pool_created_event_list {
//         global_ordinal += 1;
//         tables.create_row("pool_created_events", format!("{}:{}", event.trx_hash, global_ordinal))
//             .set("trx_hash", event.trx_hash)
//             .set("ordinal", global_ordinal)
//             .set("pool", event.pool)
//             .set("project_mint", event.project_mint)
//             .set("creator", event.creator)
//             .set("pair_token", event.pair_token)
//             .set("start_price", event.start_price)
//             .set("end_price", event.end_price)
//             .set("require_raise_usd", event.require_raise_usd)
//             .set("has_wallet_limits", event.has_wallet_limits)
//             .set("use_raydium", event.use_raydium);
//     }

//     for event in token_bought_event_list {
//         global_ordinal += 1;
//         tables.create_row("token_bought_events", format!("{}:{}", event.trx_hash, global_ordinal))
//             .set("trx_hash", event.trx_hash)
//             .set("ordinal", global_ordinal)
//             .set("pool", event.pool)
//             .set("buyer", event.buyer)
//             .set("recipient", event.recipient)
//             .set("stable_amount_in", event.stable_amount_in)
//             .set("project_tokens_out", event.project_tokens_out)
//             .set("is_locked", event.is_locked)
//             .set("new_price", event.new_price);
//     }

//     for event in token_sold_event_list {
//         global_ordinal += 1;
//         tables.create_row("token_sold_events", format!("{}:{}", event.trx_hash, global_ordinal))
//             .set("trx_hash", event.trx_hash)
//             .set("ordinal", global_ordinal)
//             .set("pool", event.pool)
//             .set("seller", event.seller)
//             .set("recipient", event.recipient)
//             .set("project_amount_in", event.project_amount_in)
//             .set("stable_amount_out", event.stable_amount_out)
//             .set("from_locked", event.from_locked)
//             .set("new_price", event.new_price);
//     }

//     Ok(tables.to_database_changes())
// }




























mod idl;
mod pb;
use anchor_lang::AnchorDeserialize;
use anchor_lang::Discriminator;
use base64::prelude::*;
use pb::substreams::v1::program::InitialBuyExecutedEvent;
use pb::substreams::v1::program::PoolCreatedEvent;
use pb::substreams::v1::program::TokenBoughtEvent;
use pb::substreams::v1::program::TokenSoldEvent;
use sologger_log_context::programs_selector::ProgramsSelector;
use sologger_log_context::sologger_log_context::LogContext;
use substreams_solana::pb::sf::solana::r#type::v1::Block;
use substreams_database_change::{pb::database::DatabaseChanges, tables::Tables};

// const PROGRAM_ID: &str = "H4fMREF6NGnuMTn4RMhaD6xmhxq89TNi3TZxgf6fnBjJ";
// const PROGRAM_ID: &str = "J55RPEwnP7oYEUb2rAyp2YCgDjDHfEpaegueH2BA6M2b";
// const PROGRAM_ID: &str = "EuWAmQcRtobK7WVu7af2jDemaWNZzYFZCzyJ5RUmaUng";
// const PROGRAM_ID: &str = "H4CcWJwS9EkAfqbMgWXvBppfSnKZHHLF1U5kA8F9Gmk";
// const PROGRAM_ID: &str = "HFYfL3VF449EFKM3kA4BcpDE7Rck2aWiJa7sBHzS5qZf";
const PROGRAM_ID: &str = "U9p6cDXQeR64bjy9Y99499M4ETYuZDqAX6fUfqq4kvt";

#[substreams::handlers::map]
fn db_out(blk: Block) -> Result<DatabaseChanges, substreams::errors::Error> {
    let mut initial_buy_executed_event_list: Vec<InitialBuyExecutedEvent> = Vec::new();
    let mut pool_created_event_list: Vec<PoolCreatedEvent> = Vec::new();
    let mut token_bought_event_list: Vec<TokenBoughtEvent> = Vec::new();
    let mut token_sold_event_list: Vec<TokenSoldEvent> = Vec::new();
    let mut global_ordinal: u64 = 0;
    
    blk.transactions().for_each(|transaction| {
        // ------------- EVENTS -------------
        let meta_wrapped = &transaction.meta;
        let meta = meta_wrapped.as_ref().unwrap();
        let programs_selector: ProgramsSelector = ProgramsSelector::new(&["*".to_string()]);
        let log_contexts = LogContext::parse_logs_basic(&meta.log_messages, &programs_selector);
        
        log_contexts
            .iter()
            .filter(|context| context.program_id == PROGRAM_ID)
            .for_each(|context| {
                context.data_logs.iter().for_each(|data| {
                    if let Ok(decoded) = BASE64_STANDARD.decode(data) {
                        let slice_u8: &mut &[u8] = &mut &decoded[..];
                        let slice_discriminator: [u8; 8] =
                            slice_u8[0..8].try_into().expect("error");
                        let static_discriminator_slice: &'static [u8] = Box::leak(Box::new(slice_discriminator));
                        
                        match static_discriminator_slice {
                            idl::idl::program::events::InitialBuyExecuted::DISCRIMINATOR => {
                                if let Ok(event) =
                                    idl::idl::program::events::InitialBuyExecuted::deserialize(
                                        &mut &slice_u8[8..],
                                    )
                                {
                                    initial_buy_executed_event_list.push(InitialBuyExecutedEvent {
                                        trx_hash: transaction.id(),
                                        pool: event.pool.to_string(),
                                        creator: event.creator.to_string(),
                                        stable_amount: event.stable_amount as u64,
                                        tokens_received: event.tokens_received as u64,
                                        is_locked: event.is_locked,
                                        new_price: event.new_price as u64,
                                    });
                                }
                            }
                            idl::idl::program::events::PoolCreated::DISCRIMINATOR => {
                                    if let Ok(event) =
                                        idl::idl::program::events::PoolCreated::deserialize(
                                            &mut &slice_u8[8..],
                                        )
                                    {
                                        let dex_type_str = match event.dex_type {
                                            idl::idl::program::types::DexType::Raydium => "Raydium".to_string(),
                                            idl::idl::program::types::DexType::Orca => "Orca".to_string(),
                                        };
                                        pool_created_event_list.push(PoolCreatedEvent {
                                            trx_hash: transaction.id(),
                                            pool: event.pool.to_string(),
                                            project_mint: event.project_mint.to_string(),
                                            creator: event.creator.to_string(),
                                            pair_token: event.pair_token.to_string(),
                                            start_price: event.start_price as u64,
                                            end_price: event.end_price as u64,
                                            require_raise_usd: event.require_raise_usd as u64,
                                            has_wallet_limits: event.has_wallet_limits,
                                            dex_type: dex_type_str,
                                        });
                                    }
                                }
                            idl::idl::program::events::TokenBought::DISCRIMINATOR => {
                                if let Ok(event) =
                                    idl::idl::program::events::TokenBought::deserialize(
                                        &mut &slice_u8[8..],
                                    )
                                {
                                    token_bought_event_list.push(TokenBoughtEvent {
                                        trx_hash: transaction.id(),
                                        pool: event.pool.to_string(),
                                        buyer: event.buyer.to_string(),
                                        recipient: event.recipient.to_string(),
                                        stable_amount_in: event.stable_amount_in as u64,
                                        project_tokens_out: event.project_tokens_out as u64,
                                        is_locked: event.is_locked,
                                        new_price: event.new_price as u64,
                                    });
                                }
                            }
                            idl::idl::program::events::TokenSold::DISCRIMINATOR => {
                                if let Ok(event) =
                                    idl::idl::program::events::TokenSold::deserialize(
                                        &mut &slice_u8[8..],
                                    )
                                {
                                    token_sold_event_list.push(TokenSoldEvent {
                                        trx_hash: transaction.id(),
                                        pool: event.pool.to_string(),
                                        seller: event.seller.to_string(),
                                        recipient: event.recipient.to_string(),
                                        project_amount_in: event.project_amount_in as u64,
                                        stable_amount_out: event.stable_amount_out as u64,
                                        from_locked: event.from_locked,
                                        new_price: event.new_price as u64,
                                    });
                                }
                            }
                            _ => {}
                        }
                    }
                });
            });
            
        // Check for CPI events in instruction data
        transaction
            .walk_instructions()
            .into_iter()
            .filter(|inst| inst.program_id().to_string() == PROGRAM_ID)
            .for_each(|inst| {
                let slice_u8: &[u8] = &inst.data()[..];
                
                if slice_u8.len() >= 16 {
                    if &slice_u8[8..16] == idl::idl::program::events::InitialBuyExecuted::DISCRIMINATOR {
                        if let Ok(event) =
                            idl::idl::program::events::InitialBuyExecuted::deserialize(
                                &mut &slice_u8[16..],
                            )
                        {
                            initial_buy_executed_event_list.push(InitialBuyExecutedEvent {
                                trx_hash: transaction.id(),
                                pool: event.pool.to_string(),
                                creator: event.creator.to_string(),
                                stable_amount: event.stable_amount as u64,
                                tokens_received: event.tokens_received as u64,
                                is_locked: event.is_locked,
                                new_price: event.new_price as u64,
                            });
                        }
                    }
                    if &slice_u8[8..16] == idl::idl::program::events::PoolCreated::DISCRIMINATOR {
                            if let Ok(event) =
                                idl::idl::program::events::PoolCreated::deserialize(
                                    &mut &slice_u8[16..],
                                )
                            {
                                let dex_type_str = match event.dex_type {
                                    idl::idl::program::types::DexType::Raydium => "Raydium".to_string(),
                                    idl::idl::program::types::DexType::Orca => "Orca".to_string(),
                                };
                                pool_created_event_list.push(PoolCreatedEvent {
                                    trx_hash: transaction.id(),
                                    pool: event.pool.to_string(),
                                    project_mint: event.project_mint.to_string(),
                                    creator: event.creator.to_string(),
                                    pair_token: event.pair_token.to_string(),
                                    start_price: event.start_price as u64,
                                    end_price: event.end_price as u64,
                                    require_raise_usd: event.require_raise_usd as u64,
                                    has_wallet_limits: event.has_wallet_limits,
                                    dex_type: dex_type_str,
                                });
                            }
                        }
                    if &slice_u8[8..16] == idl::idl::program::events::TokenBought::DISCRIMINATOR {
                        if let Ok(event) =
                            idl::idl::program::events::TokenBought::deserialize(
                                &mut &slice_u8[16..],
                            )
                        {
                            token_bought_event_list.push(TokenBoughtEvent {
                                trx_hash: transaction.id(),
                                pool: event.pool.to_string(),
                                buyer: event.buyer.to_string(),
                                recipient: event.recipient.to_string(),
                                stable_amount_in: event.stable_amount_in as u64,
                                project_tokens_out: event.project_tokens_out as u64,
                                is_locked: event.is_locked,
                                new_price: event.new_price as u64,
                            });
                        }
                    }
                    if &slice_u8[8..16] == idl::idl::program::events::TokenSold::DISCRIMINATOR {
                        if let Ok(event) =
                            idl::idl::program::events::TokenSold::deserialize(
                                &mut &slice_u8[16..],
                            )
                        {
                            token_sold_event_list.push(TokenSoldEvent {
                                trx_hash: transaction.id(),
                                pool: event.pool.to_string(),
                                seller: event.seller.to_string(),
                                recipient: event.recipient.to_string(),
                                project_amount_in: event.project_amount_in as u64,
                                stable_amount_out: event.stable_amount_out as u64,
                                from_locked: event.from_locked,
                                new_price: event.new_price as u64,
                            });
                        }
                    }
                }
            });
    });

    let mut tables = Tables::new();

    for event in initial_buy_executed_event_list {
        global_ordinal += 1;
        tables.create_row("initial_buy_executed_events", format!("{}:{}", event.trx_hash, global_ordinal))
            .set("trxHash", event.trx_hash)
            .set("ordinal", global_ordinal)
            .set("pool", event.pool)
            .set("creator", event.creator)
            .set("stableAmount", event.stable_amount)
            .set("tokensReceived", event.tokens_received)
            .set("isLocked", event.is_locked)
            .set("newPrice", event.new_price);
    }

    for event in pool_created_event_list {
        global_ordinal += 1;
        tables.create_row("pool_created_events", format!("{}:{}", event.trx_hash, global_ordinal))
            .set("trxHash", event.trx_hash)
            .set("ordinal", global_ordinal)
            .set("pool", event.pool)
            .set("projectMint", event.project_mint)
            .set("creator", event.creator)
            .set("pairToken", event.pair_token)
            .set("startPrice", event.start_price)
            .set("endPrice", event.end_price)
            .set("requireRaiseUsd", event.require_raise_usd)
            .set("hasWalletLimits", event.has_wallet_limits)
            .set("dexType", event.dex_type);
    }

    for event in token_bought_event_list {
        global_ordinal += 1;
        tables.create_row("token_bought_events", format!("{}:{}", event.trx_hash, global_ordinal))
            .set("trxHash", event.trx_hash)
            .set("ordinal", global_ordinal)
            .set("pool", event.pool)
            .set("buyer", event.buyer)
            .set("recipient", event.recipient)
            .set("stableAmountIn", event.stable_amount_in)
            .set("projectTokensOut", event.project_tokens_out)
            .set("isLocked", event.is_locked)
            .set("newPrice", event.new_price);
    }

    for event in token_sold_event_list {
        global_ordinal += 1;
        tables.create_row("token_sold_events", format!("{}:{}", event.trx_hash, global_ordinal))
            .set("trxHash", event.trx_hash)
            .set("ordinal", global_ordinal)
            .set("pool", event.pool)
            .set("seller", event.seller)
            .set("recipient", event.recipient)
            .set("projectAmountIn", event.project_amount_in)
            .set("stableAmountOut", event.stable_amount_out)
            .set("fromLocked", event.from_locked)
            .set("newPrice", event.new_price);
    }

    Ok(tables.to_database_changes())
}