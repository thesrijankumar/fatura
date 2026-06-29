#![cfg(test)]

use super::*;
use soroban_sdk::{Env, String};

#[test]
fn test_tip_jar_page() {
    let env = Env::default();
    let contract_id = env.register(Contract, ());
    let client = ContractClient::new(&env, &contract_id);

    client.init_page(
        &String::from_str(&env, "Tip Jar Page"),
        &String::from_str(&env, "Scan the QR code to support the project."),
        &String::from_str(&env, "https://example.com/qr-code"),
    );

    assert_eq!(
        client.get_title(),
        String::from_str(&env, "Tip Jar Page")
    );
    assert_eq!(
        client.get_description(),
        String::from_str(&env, "Scan the QR code to support the project.")
    );
    assert_eq!(
        client.get_qr_uri(),
        String::from_str(&env, "https://example.com/qr-code")
    );

    let total = client.tip(&10_i128);
    assert_eq!(total, 10_i128);
    assert_eq!(client.total_tips(), 10_i128);

    let total = client.tip(&20_i128);
    assert_eq!(total, 30_i128);
    assert_eq!(client.total_tips(), 30_i128);
}
