#![no_std]
use soroban_sdk::{contract, contractimpl, symbol, Env, String, Symbol};

#[contract]
pub struct Contract;

const TITLE_KEY: Symbol = symbol!("TITLE");
const DESCRIPTION_KEY: Symbol = symbol!("DESCRIPTION");
const QR_URI_KEY: Symbol = symbol!("QR_URI");
const TOTAL_TIPS_KEY: Symbol = symbol!("TOTAL_TIPS");

#[contractimpl]
impl Contract {
    pub fn init_page(env: Env, title: String, description: String, qr_uri: String) {
        env.storage().set(&TITLE_KEY, &title);
        env.storage().set(&DESCRIPTION_KEY, &description);
        env.storage().set(&QR_URI_KEY, &qr_uri);
        env.storage().set(&TOTAL_TIPS_KEY, &0_i128);
    }

    pub fn get_title(env: Env) -> String {
        env.storage()
            .get(&TITLE_KEY)
            .unwrap_or_else(|| String::from_str(&env, "Tip Jar"))
    }

    pub fn get_description(env: Env) -> String {
        env.storage()
            .get(&DESCRIPTION_KEY)
            .unwrap_or_else(|| {
                String::from_str(&env, "Support the creator with a one-time tip.")
            })
    }

    pub fn get_qr_uri(env: Env) -> String {
        env.storage()
            .get(&QR_URI_KEY)
            .unwrap_or_else(|| String::from_str(&env, ""))
    }

    pub fn tip(env: Env, amount: i128) -> i128 {
        if amount <= 0 {
            env.panic("Tip amount must be positive");
        }
        let current: i128 = env.storage().get(&TOTAL_TIPS_KEY).unwrap_or(0_i128);
        let next = current + amount;
        env.storage().set(&TOTAL_TIPS_KEY, &next);
        next
    }

    pub fn total_tips(env: Env) -> i128 {
        env.storage().get(&TOTAL_TIPS_KEY).unwrap_or(0_i128)
    }
}

mod test;
