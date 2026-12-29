//! Pending spends signed with `SIGHASH_UNIFIED` must reach the wallet before they confirm.
//!
//! Bitcoin Knots signs with hash type 0x21 by default since the change of proof of work to
//! `BLAKE2b`. `bdk_wallet` 3.2.1 verifies pending spends of the wallet's own coins, does not know
//! that hash type, and silently drops them, so no alert goes out until they are mined.

use std::sync::Arc;

use bdk_wallet::bitcoin::{Network, Transaction, consensus::encode::deserialize_hex};
use bdk_wallet::chain::TxUpdate;
use bdk_wallet::{Update, Wallet};

/// Mainnet transaction 93adfd29c1e803218134b5d0d7c670c3a3471e99c2da1e62c84054b377d1c85f,
/// mined at height 987832, whose only signature ends in 0x21.
const SPEND_HEX: &str = "020000000001011fb37248a79ee5ba2a71d12ccfd1169f749600d677b390e851bb59044c1633550000000000fdffffff01cb62cd1d000000001976a914b3079918e71fe0cdea68f91a0ab143699e0961ab88ac024730440220170f851ebe711b880e5d8a293381fd3e42ac3e53f5ac459960a59b9ce8ad9cb502203101cc8e14a5de8515863dc896bd2b454127ff50447f77772ef136ee3c026b35212103f634d5796a441be1d51143c1ca36650555ff6b8959c14ada94174648308b91bc00000000";
/// The transaction whose output 0 it spends.
const FUNDING_HEX: &str = "020000000001016e4baa5dc3972bd6698443b882a4f1684b7f4634b17570b92478ac17ccdec29b00000000000000000001c563cd1d00000000160014f42e27fe34673bfd844162365542f48b49e121f1040047304402206a2b089426a59e1933dac586f864aa8e8e7f71083afec9de445c26c73338860b02200a23f0caccdc151aaa245f9628f7fc82511f5d850317030de136f238a8c01668214730440220362278d8f526e7b450a62b0e278752e031b6423ba9ed29a9fa335473dc4c300102203a99a3ad28bb24765f2a27734d111ad63fe5fb21990a10192b35dbee47cb79bf2147522102f305b52b0beed63df4105aa3e058e51b36626a3eabe70468bc61474aa66fc31f21028cfe0f4f63d5ad33d61063d950bb7b587d55b4b90404a27d3ba372fe4fda3f9352ae00000000";
/// The key that output pays.
const DESCRIPTOR: &str = "wpkh(03f634d5796a441be1d51143c1ca36650555ff6b8959c14ada94174648308b91bc)";

#[test]
fn pending_unified_sighash_spend_is_recorded() {
    let funding: Transaction = deserialize_hex(FUNDING_HEX).expect("funding tx");
    let spend: Transaction = deserialize_hex(SPEND_HEX).expect("spending tx");
    let spend_txid = spend.compute_txid();
    assert_eq!(spend.input[0].witness[0].last(), Some(&0x21));

    let mut wallet = Wallet::create_single(DESCRIPTOR)
        .network(Network::Bitcoin)
        .create_wallet_no_persist()
        .expect("wallet");

    let mut tx_update = TxUpdate::default();
    tx_update.seen_ats = [(funding.compute_txid(), 1), (spend_txid, 2)].into();
    tx_update.txs = vec![Arc::new(funding), Arc::new(spend)];
    wallet
        .apply_update(Update {
            tx_update,
            ..Default::default()
        })
        .expect("update");

    assert!(wallet.get_tx(spend_txid).is_some());
    assert_eq!(wallet.balance().total().to_sat(), 0);
}
