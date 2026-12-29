use requant_browser_core::execute;
use requant_consensus::{
    params::Network,
    tx::{Input, OutPoint, Output, Tx},
};
use requant_wallet_portable::wallet::{Unsigned, WalletFile};
use serde_json::{json, Value};

const PASS: &str = "public-unfunded-review-fixture";

fn fixture(output_count: usize, after_height: u64) -> (String, Unsigned) {
    let wallet =
        WalletFile::new(&Network::test(), &[7; 32], Some(PASS), &[1; 16], &[2; 24]).unwrap();
    let parent = Tx::Coinbase {
        height: 1,
        extra: vec![],
        outputs: vec![Output {
            value: 10_000_000,
            pkh: wallet.receive[0],
        }],
    };
    let mut input = Input::new(OutPoint {
        txid: parent.txid(),
        vout: 0,
    });
    input.after_height = after_height;
    let payment = Unsigned {
        network: "test".into(),
        tx: Tx::Transfer {
            inputs: vec![input],
            outputs: vec![
                Output {
                    value: 1000,
                    pkh: [9; 32]
                };
                output_count
            ],
        },
        paths: vec![(0, 0)],
        change: vec![],
        prev: vec![parent],
    };
    (wallet.to_text(), payment)
}

#[test]
fn offline_payment_over_relay_budget_cannot_be_reviewed_or_signed() {
    for after_height in [0, 1] {
        let (file, payment) = fixture(2497, after_height);
        assert!(payment.tx.encode().len() > 100_000);
        let args = json!({"file":file,"unsigned":payment.to_text(),"password":"wrong-password"})
            .to_string();
        for op in ["reviewOffline", "sign"] {
            assert_eq!(
                execute(op, &args).unwrap_err(),
                "Unsigned payment is too large."
            );
        }
    }
}

#[test]
fn offline_input_cap_uses_transaction_inputs_before_unlocking() {
    let (file, mut payment) = fixture(1, 0);
    let Tx::Transfer { inputs, .. } = &mut payment.tx else {
        unreachable!()
    };
    *inputs = (0..601)
        .map(|vout| {
            Input::new(OutPoint {
                txid: [1; 32],
                vout,
            })
        })
        .collect();
    // Legacy-key imports need not contain HD paths. The actual input list is authoritative.
    payment.paths.clear();
    assert!(payment.tx.encode().len() <= 100_000);
    let args =
        json!({"file":file,"unsigned":payment.to_text(),"password":"wrong-password"}).to_string();
    for op in ["reviewOffline", "sign"] {
        assert_eq!(
            execute(op, &args).unwrap_err(),
            "Unsigned payment has too many inputs."
        );
    }
}

#[test]
fn offline_payment_below_relay_budget_still_reviews_signs_and_imports() {
    for after_height in [0, 1] {
        let (file, payment) = fixture(2496, after_height);
        let unsigned_size = payment.tx.encode().len();
        assert!(unsigned_size <= 100_000);
        let args = json!({"file":file,"unsigned":payment.to_text(),"password":PASS}).to_string();
        let review: Value =
            serde_json::from_str(&execute("reviewOffline", &args).unwrap()).unwrap();
        let signed: Value = serde_json::from_str(&execute("sign", &args).unwrap()).unwrap();
        assert_eq!(signed["review"], review["review"]);
        let bytes = hex::decode(signed["hex"].as_str().unwrap()).unwrap();
        assert_eq!(bytes.len(), unsigned_size);
        let imported: Value = serde_json::from_str(
            &execute("signed", &json!({"hex":signed["hex"]}).to_string()).unwrap(),
        )
        .unwrap();
        assert_eq!(imported["txid"], signed["txid"]);
    }
}
