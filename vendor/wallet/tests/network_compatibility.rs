use requant_consensus::{
    params::{MainnetLaunch, Network},
    tx::{pkh, Input, OutPoint, Output, Tx},
    u256::U256,
};
use requant_wallet_portable::{
    hd,
    wallet::{Unsigned, WalletFile},
};
use serde_json::json;

fn main_candidate() -> Network {
    MainnetLaunch {
        genesis_time: 1_800_000_000,
        genesis_target: U256::low_mask(229),
        dev_fund: [42; 32],
        wallet_coin_type: 777_777,
        seeds: &["a.example:9333", "b.example:9333"],
    }
    .network()
    .unwrap()
}

#[test]
fn same_phrase_separates_main_keys_and_preserves_legacy_recovery() {
    let entropy = [7; 32];
    let seed = hd::seed_of(&entropy, "");
    let test = Network::test();
    let main = main_candidate();
    let old = WalletFile::new(&test, &entropy, None, &[0; 16], &[0; 24]).unwrap();
    let new = WalletFile::new(&main, &entropy, None, &[0; 16], &[0; 24]).unwrap();
    let legacy_key = hd::Node::derive(&seed[..], &[44, 1, 0, 0, 0]);
    let legacy_key = ed25519_dalek::SigningKey::from_bytes(&legacy_key.key);
    assert_eq!(old.receive[0], pkh(&legacy_key.verifying_key().to_bytes()));
    assert_ne!(old.receive[0], new.receive[0]);
    let mut text: serde_json::Value = serde_json::from_str(&old.to_text()).unwrap();
    text.as_object_mut().unwrap().remove("coin_type");
    assert_eq!(WalletFile::parse(&text.to_string()).unwrap().receive, old.receive);
    let restored = WalletFile::parse_for_network(&main, &new.to_text()).unwrap();
    assert_eq!(restored.receive, new.receive);
    assert!(restored.keyring(&seed).contains_key(&new.receive[0]));
    assert!(WalletFile::parse_for_network(&main, &old.to_text()).is_err());
    let mut wrong: serde_json::Value = serde_json::from_str(&new.to_text()).unwrap();
    wrong["coin_type"] = json!(1);
    assert!(WalletFile::parse_for_network(&main, &wrong.to_string()).is_err());
    wrong.as_object_mut().unwrap().remove("coin_type");
    assert!(WalletFile::parse_for_network(&main, &wrong.to_string()).is_err());
}

#[test]
fn offline_candidate_payment_uses_the_main_path_and_signing_domain() {
    let net = main_candidate();
    let seed = hd::seed_of(&[7; 32], "");
    let w = WalletFile::new(&net, &[7; 32], None, &[0; 16], &[0; 24]).unwrap();
    let prev = Tx::Coinbase { height: 1, extra: vec![], outputs: vec![Output { value: 10000, pkh: w.receive[0] }] };
    let payment = Unsigned {
        network: "main".into(),
        paths: vec![(0, 0)],
        change: vec![(1, 1, 0)],
        tx: Tx::Transfer {
            inputs: vec![Input::new(OutPoint { txid: prev.txid(), vout: 0 })],
            outputs: vec![Output { value: 5000, pkh: [9; 32] }, Output { value: 4000, pkh: w.change[0] }],
        },
        prev: vec![prev],
    };
    assert_eq!(payment.review_for_network(&net, &seed).unwrap().fee, 1000);
    assert!(payment.review_for_network(&Network::test(), &seed).is_err());
    let tx = payment.sign(&net, &seed);
    tx.check_standalone(&net.chain_id).unwrap();
    assert!(tx.check_standalone(&Network::test().chain_id).is_err());
}


#[test]
fn unapproved_main_and_malformed_path_are_rejected() {
    assert!(Network::mainnet().is_err());
    assert!(Network::named("main").is_err());
    assert!(Network::by_name("main").is_none());
    let wallet = WalletFile::new(&Network::test(), &[7; 32], None, &[0; 16], &[0; 24]).unwrap();
    let original: serde_json::Value = serde_json::from_str(&wallet.to_text()).unwrap();
    for value in [json!(null), json!("1"), json!(-1), json!(1.5), json!(2), json!(4294967296u64)] {
        let mut bad = original.clone();
        bad["coin_type"] = value;
        assert!(WalletFile::parse(&bad.to_string()).is_err());
    }
    let mut bad = original;
    for name in ["main", "unknown"] {
        bad["network"] = json!(name);
        assert!(WalletFile::parse(&bad.to_string()).is_err());
    }
}

#[test]
fn public_network_compatibility_vectors() {
    let net = Network::test();
    let wallet = WalletFile::new(&net, &[7; 32], None, &[0; 16], &[0; 24]).unwrap();
    let main = main_candidate();
    let candidate = WalletFile::new(&main, &[7; 32], None, &[0; 16], &[0; 24]).unwrap();
    let vectors = json!({
        "test_chain_id": hex::encode(net.chain_id),
        "test_genesis": hex::encode(requant_consensus::block::genesis(&net).id(&net)),
        "test_receive": requant_consensus::address::address(&net, &wallet.receive[0]),
        "test_change": requant_consensus::address::address(&net, &wallet.change[0]),
        "candidate_chain_id": hex::encode(main.chain_id),
        "candidate_genesis": hex::encode(requant_consensus::block::genesis(&main).id(&main)),
        "candidate_receive": requant_consensus::address::address(&main, &candidate.receive[0]),
        "candidate_change": requant_consensus::address::address(&main, &candidate.change[0])
    });
    let reference: serde_json::Value = serde_json::from_str(include_str!("network-vectors.json")).unwrap();
    assert_eq!(vectors, reference, "portable wallet differs from core 9334c041 public vectors");
}

#[test]
fn malformed_non_ascii_key_returns_error_instead_of_panicking() {
    // 64 bytes, but a two-byte hex slice would split the three-byte character.
    let bad = format!("€{}", "0".repeat(61));
    assert_eq!(bad.len(), 64);
    assert!(requant_wallet_portable::decrypt_key(&bad, None).is_err());
}
