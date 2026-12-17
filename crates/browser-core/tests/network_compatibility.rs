use requant_browser_core::execute;
use requant_consensus::{block::genesis, params::Network};
use serde_json::{json, Value};
fn envelope(result: Value) -> String {
    json!({"result":result,"error":null}).to_string()
}

#[test]
fn node_identity_accepts_legacy_and_matching_fields_but_rejects_conflicts() {
    let net = Network::test();
    let genesis_id = hex::encode(genesis(&net).id(&net));
    let block = envelope(json!({"id":genesis_id}));
    let status = json!({"network":"test", "tip":"01".repeat(32), "height":10, "peers":2});
    let check = |status: Value, block: &str| {
        execute(
            "info",
            &json!({"raw":envelope(status),"genesis":block}).to_string(),
        )
    };
    assert!(check(status.clone(), &block).is_ok());
    let mut current = status;
    current["chain_id"] = json!(hex::encode(net.chain_id));
    current["genesis"] = json!(genesis_id);
    assert!(check(current.clone(), &block).is_ok());
    for field in ["network", "chain_id", "genesis"] {
        for value in [
            json!(null),
            json!(false),
            json!(10),
            json!(""),
            json!("ab".repeat(32)),
        ] {
            let mut bad = current.clone();
            bad[field] = value;
            assert!(check(bad, &block).is_err(), "accepted conflicting {field}");
        }
    }
    assert!(check(current, &envelope(json!({"id":"ab".repeat(32)}))).is_err());
}

#[test]
fn encrypted_legacy_backup_keeps_addresses_and_rejects_path_tampering() {
    use requant_wallet_portable::wallet::WalletFile;
    let pass = "public-unfunded-fixture-password";
    let wallet =
        WalletFile::new(&Network::test(), &[7; 32], Some(pass), &[1; 16], &[2; 24]).unwrap();
    let mut file: Value = serde_json::from_str(&wallet.to_text()).unwrap();
    file.as_object_mut().unwrap().remove("coin_type");
    let result: Value = serde_json::from_str(
        &execute(
            "import",
            &json!({"file":file.to_string(),"password":pass}).to_string(),
        )
        .unwrap(),
    )
    .unwrap();
    assert_eq!(
        result["meta"]["address"],
        requant_consensus::address::address(&Network::test(), &wallet.receive[0])
    );
    file["coin_type"] = json!(2);
    assert!(execute(
        "import",
        &json!({"file":file.to_string(),"password":pass}).to_string()
    )
    .is_err());
    file["coin_type"] = json!(1);
    file["network"] = json!("main");
    assert!(execute(
        "import",
        &json!({"file":file.to_string(),"password":pass}).to_string()
    )
    .is_err());
}
