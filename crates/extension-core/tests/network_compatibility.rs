use requant_consensus::{block::genesis, params::Network};
use requant_extension_core::execute;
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
