use candid::{CandidType, Deserialize};
use ic_cdk::{query, update};
use std::collections::HashMap;

type AccountId = String;

#[derive(CandidType, Deserialize, Clone, Default)]
struct Token {
    balances: HashMap<AccountId, u64>,
    total_supply: u64,
    decimals: u8,
    name: String,
    symbol: String,
}

thread_local! {
    static TOKEN: std::cell::RefCell<Token> = std::cell::RefCell::new(Token {
        balances: HashMap::new(),
        total_supply: 0,
        decimals: 8,
        name: "AdiMon".to_string(),
        symbol: "ADHI".to_string(),
    });
}

#[update]
fn init_token() {
    let caller = ic_cdk::api::caller().to_text();
    TOKEN.with(|t| {
        let mut token = t.borrow_mut();
        token.total_supply = 1_000_000;
        token.balances.insert(caller, 1_000_000);
    });
}

#[query]
fn balance_of(account: AccountId) -> u64 {
    TOKEN.with(|t| *t.borrow().balances.get(&account).unwrap_or(&0))
}

#[update]
fn transfer(to: AccountId, amount: u64) -> bool {
    let caller = ic_cdk::api::caller().to_text();
    TOKEN.with(|t| {
        let mut token = t.borrow_mut();
        let sender_balance = token.balances.get(&caller).cloned().unwrap_or(0);
        if sender_balance < amount {
            return false;
        }
        token.balances.insert(caller.clone(), sender_balance - amount);
        let receiver_balance = token.balances.get(&to).cloned().unwrap_or(0);
        token.balances.insert(to, receiver_balance + amount);
        true
    })
}

#[update]
fn mint(to: AccountId, amount: u64) -> bool {
    TOKEN.with(|t| {
        let mut token = t.borrow_mut();
        let current_balance = token.balances.get(&to).cloned().unwrap_or(0);
        token.balances.insert(to, current_balance + amount);
        token.total_supply += amount;
        true
    })
}