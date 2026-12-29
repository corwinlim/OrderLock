#![no_std]
use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype, symbol_short, token, Address, Env,
};

#[contract]
pub struct Wallet;

#[contracttype]
#[derive(Clone)]
pub struct Policy {
    pub owner: Address,
    pub agent: Address,
    pub vendor: Address,
    pub asset: Address,
    pub cap: i128,
    pub remaining: i128,
    pub next: u64,
    pub revoked: bool,
}

#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    Invalid = 1,
    Revoked = 2,
    WrongOrder = 3,
    OverCap = 4,
    OverBudget = 5,
}

fn save(env: &Env, policy: &Policy) {
    env.storage()
        .instance()
        .set(&symbol_short!("policy"), policy);
}

#[contractimpl]
impl Wallet {
    pub fn __constructor(
        env: Env,
        owner: Address,
        agent: Address,
        vendor: Address,
        asset: Address,
        cap: i128,
        budget: i128,
    ) {
        assert!(owner != agent && agent != vendor && cap > 0 && budget >= cap);
        save(
            &env,
            &Policy {
                owner,
                agent,
                vendor,
                asset,
                cap,
                remaining: budget,
                next: 1,
                revoked: false,
            },
        );
    }

    pub fn policy(env: Env) -> Policy {
        env.storage()
            .instance()
            .get(&symbol_short!("policy"))
            .unwrap()
    }

    pub fn pay(env: Env, order: u64, amount: i128) -> Result<(), Error> {
        let mut p = Self::policy(env.clone());
        p.agent.require_auth();
        if p.revoked {
            return Err(Error::Revoked);
        }
        if order != p.next {
            return Err(Error::WrongOrder);
        }
        if amount <= 0 {
            return Err(Error::Invalid);
        }
        if amount > p.cap {
            return Err(Error::OverCap);
        }
        if amount > p.remaining {
            return Err(Error::OverBudget);
        }
        p.remaining -= amount;
        p.next += 1;
        save(&env, &p);
        token::Client::new(&env, &p.asset).transfer(
            &env.current_contract_address(),
            &p.vendor,
            &amount,
        );
        Ok(())
    }

    pub fn revoke(env: Env) {
        let mut p = Self::policy(env.clone());
        p.owner.require_auth();
        p.revoked = true;
        save(&env, &p);
    }

    pub fn recover(env: Env) {
        let p = Self::policy(env.clone());
        p.owner.require_auth();
        assert!(p.revoked);
        let asset = token::Client::new(&env, &p.asset);
        let wallet = env.current_contract_address();
        let balance = asset.balance(&wallet);
        if balance > 0 {
            asset.transfer(&wallet, &p.owner, &balance);
        }
    }
}

#[cfg(test)]
mod test;
