use {
    anchor_lang::{prelude::Pubkey as AnchorPubkey, InstructionData, ToAccountMetas},
    anchor_lang::solana_program::{instruction::Instruction, system_program},
    litesvm::LiteSVM,
    solana_address::Address,
    solana_keypair::Keypair,
    solana_message::{Message, VersionedMessage},
    solana_pubkey::Pubkey,
    solana_signer::Signer,
    solana_transaction::versioned::VersionedTransaction,
    vault_challenge::VAULT_SEED,
};

fn anchor_pubkey(pk: Pubkey) -> AnchorPubkey {
    AnchorPubkey::from(pk.to_bytes())
}

fn solana_address(pk: Pubkey) -> Address {
    Address::from(pk.to_bytes())
}

#[test]
fn test_initialize() {
    let program_id = Pubkey::from(vault_challenge::id().to_bytes());
    let authority = Keypair::new();
    let max_withdraw = 1_000_000_000; // 1 SOL per transaction

    let (vault, _bump) = Pubkey::find_program_address(
        &[VAULT_SEED, authority.pubkey().as_ref()],
        &program_id,
    );

    let mut svm = LiteSVM::new();
    let bytes = include_bytes!("../../../target/deploy/vault_challenge.so");
    svm.add_program(solana_address(program_id), bytes).unwrap();
    svm.airdrop(&authority.pubkey(), 2_000_000_000).unwrap();

    let instruction = Instruction::new_with_bytes(
        anchor_pubkey(program_id),
        &vault_challenge::instruction::Initialize { max_withdraw }.data(),
        vault_challenge::accounts::Initialize {
            vault: anchor_pubkey(vault),
            authority: anchor_pubkey(authority.pubkey()),
            system_program: anchor_pubkey(Pubkey::from(system_program::ID.to_bytes())),
        }
        .to_account_metas(None),
    );

    let blockhash = svm.latest_blockhash();
    let msg = Message::new_with_blockhash(
        &[instruction],
        Some(&authority.pubkey()),
        &blockhash,
    );
    let tx =
        VersionedTransaction::try_new(VersionedMessage::Legacy(msg), &[authority]).unwrap();

    let res = svm.send_transaction(tx);
    if let Err(err) = &res {
        eprintln!("initialize failed: {:?}", err);
    }
    assert!(res.is_ok(), "initialize failed: {:?}", res.err());

    let vault_account = svm
        .get_account(&solana_address(vault))
        .expect("vault account missing");
    assert!(vault_account.lamports > 0, "vault should hold rent-exempt lamports");
    assert_eq!(
        vault_account.owner,
        solana_address(program_id),
        "vault should be owned by program"
    );
}
