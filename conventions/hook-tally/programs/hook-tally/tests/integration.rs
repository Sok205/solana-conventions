use anchor_lang::{
    solana_program::{
        instruction::{AccountMeta, Instruction},
        pubkey::Pubkey,
        system_program,
    },
    AccountDeserialize,
};
use hook_tally::{Counter, ID as PROGRAM_ID};
use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::Message;
use solana_signer::Signer;
use solana_system_interface::instruction::create_account;
use solana_transaction::Transaction;
use spl_discriminator::SplDiscriminate;
use spl_token_2022_interface::{
    extension::{
        transfer_hook::instruction::initialize as initialize_transfer_hook, ExtensionType,
    },
    instruction::{initialize_account3, initialize_mint2, mint_to, transfer_checked},
    state::{Account as Token2022Account, Mint},
    ID as TOKEN_2022_ID,
};
use spl_transfer_hook_interface::instruction::InitializeExtraAccountMetaListInstruction;
use std::path::Path;

const LAMPORTS_PER_SOL: u64 = 1_000_000_000;

fn fresh_svm_with_funded_payer() -> (LiteSVM, Keypair) {
    let mut svm = LiteSVM::new();
    let program_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../target/deploy/hook_tally.so");
    svm.add_program_from_file(PROGRAM_ID, &program_path)
        .expect("failed to load program .so");

    let payer = Keypair::new();
    svm.airdrop(&payer.pubkey(), 10 * LAMPORTS_PER_SOL)
        .expect("airdrop failed");

    (svm, payer)
}

fn create_mint_with_transfer_hook(svm: &mut LiteSVM, payer: &Keypair) -> Keypair {
    let mint = Keypair::new();

    let mint_size =
        ExtensionType::try_calculate_account_len::<Mint>(&[ExtensionType::TransferHook])
            .expect("failed to calculate mint size with TransferHook extension");
    let mint_rent = svm.minimum_balance_for_rent_exemption(mint_size);

    let allocate_ix = create_account(
        &payer.pubkey(),
        &mint.pubkey(),
        mint_rent,
        mint_size as u64,
        &TOKEN_2022_ID,
    );
    let init_hook_ix = initialize_transfer_hook(
        &TOKEN_2022_ID,
        &mint.pubkey(),
        Some(payer.pubkey()),
        Some(PROGRAM_ID),
    )
    .expect("failed to build init_transfer_hook ix");
    let init_mint_ix = initialize_mint2(
        &TOKEN_2022_ID,
        &mint.pubkey(),
        &payer.pubkey(),
        None,
        6,
    )
    .expect("failed to build initialize_mint2 ix");

    let blockhash = svm.latest_blockhash();
    let message = Message::new_with_blockhash(
        &[allocate_ix, init_hook_ix, init_mint_ix],
        Some(&payer.pubkey()),
        &blockhash,
    );
    let tx = Transaction::new(&[payer, &mint], message, blockhash);
    svm.send_transaction(tx).expect("mint creation failed");

    mint
}

#[test]
fn program_loads() {
    let (svm, _payer) = fresh_svm_with_funded_payer();
    let account = svm
        .get_account(&PROGRAM_ID)
        .expect("program account should exist after deploy");
    assert!(account.executable, "loaded account should be executable");
}

#[test]
fn creates_mint_with_transfer_hook() {
    let (mut svm, payer) = fresh_svm_with_funded_payer();
    let mint = create_mint_with_transfer_hook(&mut svm, &payer);

    let mint_account = svm
        .get_account(&mint.pubkey())
        .expect("mint account should exist after init");
    assert_eq!(
        mint_account.owner, TOKEN_2022_ID,
        "mint should be owned by Token-2022"
    );

    let expected_size =
        ExtensionType::try_calculate_account_len::<Mint>(&[ExtensionType::TransferHook])
            .expect("size calc failed");
    assert_eq!(
        mint_account.data.len(),
        expected_size,
        "mint should be sized for the TransferHook extension"
    );
}

/// Calls our program's `initialize_extra_account_meta_list` instruction.
/// Returns the (EAML PDA, Counter PDA) pair so the caller can verify state.
fn init_eaml_for(svm: &mut LiteSVM, payer: &Keypair, mint_key: &Pubkey) -> (Pubkey, Pubkey) {
    let (eaml_pda, _) = Pubkey::find_program_address(
        &[b"extra-account-metas", mint_key.as_ref()],
        &PROGRAM_ID,
    );
    let (counter_pda, _) = Pubkey::find_program_address(
        &[b"counter", mint_key.as_ref()],
        &PROGRAM_ID,
    );

    let mut data = Vec::new();
    data.extend_from_slice(InitializeExtraAccountMetaListInstruction::SPL_DISCRIMINATOR_SLICE);

    let init_ix = Instruction {
        program_id: PROGRAM_ID,
        accounts: vec![
            AccountMeta::new(payer.pubkey(), true),
            AccountMeta::new(eaml_pda, false),
            AccountMeta::new_readonly(*mint_key, false),
            AccountMeta::new(counter_pda, false),
            AccountMeta::new_readonly(system_program::ID, false),
        ],
        data,
    };

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[init_ix], Some(&payer.pubkey()), &blockhash);
    let tx = Transaction::new(&[payer], msg, blockhash);
    svm.send_transaction(tx).expect("EAML init failed");

    (eaml_pda, counter_pda)
}

/// Creates a Token-2022 token account for `mint_key`, owned by `owner_key`.
/// Sizes the account to include the TransferHookAccount extension that
/// Token-2022 auto-initializes for any mint with a transfer hook.
fn create_token_2022_account(
    svm: &mut LiteSVM,
    payer: &Keypair,
    mint_key: &Pubkey,
    owner_key: &Pubkey,
) -> Pubkey {
    let account = Keypair::new();
    let size = ExtensionType::try_calculate_account_len::<Token2022Account>(&[
        ExtensionType::TransferHookAccount,
    ])
    .expect("token account size calc failed");
    let rent = svm.minimum_balance_for_rent_exemption(size);

    let allocate_ix = create_account(
        &payer.pubkey(),
        &account.pubkey(),
        rent,
        size as u64,
        &TOKEN_2022_ID,
    );
    let init_ix = initialize_account3(&TOKEN_2022_ID, &account.pubkey(), mint_key, owner_key)
        .expect("init account ix build failed");

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(
        &[allocate_ix, init_ix],
        Some(&payer.pubkey()),
        &blockhash,
    );
    let tx = Transaction::new(&[payer, &account], msg, blockhash);
    svm.send_transaction(tx).expect("token account creation failed");

    account.pubkey()
}

#[test]
fn initializes_extra_account_meta_list() {
    let (mut svm, payer) = fresh_svm_with_funded_payer();
    let mint = create_mint_with_transfer_hook(&mut svm, &payer);

    let (eaml_pda, counter_pda) = init_eaml_for(&mut svm, &payer, &mint.pubkey());

    // Verify ExtraAccountMetaList PDA exists, is owned by us, and has TLV data
    let eaml_account = svm.get_account(&eaml_pda).expect("EAML should exist");
    assert_eq!(eaml_account.owner, PROGRAM_ID);
    assert!(!eaml_account.data.is_empty(), "EAML should have TLV data");

    // Verify Counter PDA exists, owned by us, fresh state
    let counter_account = svm.get_account(&counter_pda).expect("Counter should exist");
    assert_eq!(counter_account.owner, PROGRAM_ID);

    let counter = Counter::try_deserialize(&mut &counter_account.data[..])
        .expect("Counter should deserialize");
    assert_eq!(counter.counter, 0, "fresh Counter should start at zero");

    let (_, expected_bump) =
        Pubkey::find_program_address(&[b"counter", mint.pubkey().as_ref()], &PROGRAM_ID);
    assert_eq!(
        counter.bump, expected_bump,
        "Counter.bump must equal canonical PDA bump"
    );
}

#[test]
fn transfer_increments_counter() {
    let (mut svm, payer) = fresh_svm_with_funded_payer();
    let mint = create_mint_with_transfer_hook(&mut svm, &payer);
    let (eaml_pda, counter_pda) = init_eaml_for(&mut svm, &payer, &mint.pubkey());

    // Source token account: owned by payer (so payer signs the transfer)
    // Destination token account: owned by a fresh, otherwise-irrelevant keypair
    let dest_owner = Keypair::new();
    let source_token = create_token_2022_account(&mut svm, &payer, &mint.pubkey(), &payer.pubkey());
    let dest_token =
        create_token_2022_account(&mut svm, &payer, &mint.pubkey(), &dest_owner.pubkey());

    // Mint 100 tokens to source so we have something to transfer
    let mint_to_ix = mint_to(
        &TOKEN_2022_ID,
        &mint.pubkey(),
        &source_token,
        &payer.pubkey(), // mint authority
        &[],
        100,
    )
    .expect("mint_to ix build failed");

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[mint_to_ix], Some(&payer.pubkey()), &blockhash);
    let tx = Transaction::new(&[&payer], msg, blockhash);
    svm.send_transaction(tx).expect("mint_to failed");

    // Build transfer_checked, then append the accounts Token-2022 needs to
    // CPI into our hook program. Order is fixed by spl-transfer-hook-interface:
    //   1. Resolved extras (here: counter PDA, writable)
    //   2. The hook program ID (read-only)
    //   3. The EAML PDA (read-only)
    let mut transfer_ix = transfer_checked(
        &TOKEN_2022_ID,
        &source_token,
        &mint.pubkey(),
        &dest_token,
        &payer.pubkey(), // source token's owner == transfer authority
        &[],
        10, // amount — well under our 50-token hook limit
        6,  // decimals (matches initialize_mint2 in create_mint helper)
    )
    .expect("transfer_checked ix build failed");

    transfer_ix
        .accounts
        .push(AccountMeta::new(counter_pda, false));
    transfer_ix
        .accounts
        .push(AccountMeta::new_readonly(PROGRAM_ID, false));
    transfer_ix
        .accounts
        .push(AccountMeta::new_readonly(eaml_pda, false));

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(&[transfer_ix], Some(&payer.pubkey()), &blockhash);
    let tx = Transaction::new(&[&payer], msg, blockhash);

    let result = svm.send_transaction(tx);
    assert!(
        result.is_ok(),
        "transfer_checked failed: {:?}",
        result.err()
    );

    // Verify the hook fired: counter went 0 → 1
    let counter_account = svm.get_account(&counter_pda).expect("Counter should exist");
    let counter = Counter::try_deserialize(&mut &counter_account.data[..])
        .expect("Counter should deserialize");
    assert_eq!(counter.counter, 1, "counter should have incremented by 1");
}
