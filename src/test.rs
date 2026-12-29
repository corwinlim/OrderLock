use super::*;
use soroban_sdk::testutils::Address as _;

#[test]
fn purchase_lifecycle() {
    let e = Env::default();
    let owner = Address::generate(&e);
    let agent = Address::generate(&e);
    let vendor = Address::generate(&e);
    let asset = e
        .register_stellar_asset_contract_v2(owner.clone())
        .address();
    let id = e.register(Wallet, (&owner, &agent, &vendor, &asset, 60i128, 100i128));
    let w = WalletClient::new(&e, &id);
    let t = token::Client::new(&e, &asset);
    assert!(w.try_pay(&1, &60).is_err());
    assert!(w.try_revoke().is_err());
    e.mock_all_auths();
    assert!(w.try_pay(&1, &60).is_err());
    assert_eq!(w.policy().next, 1);
    assert_eq!(w.policy().remaining, 100);
    token::StellarAssetClient::new(&e, &asset).mint(&id, &120);
    assert_eq!(w.try_pay(&1, &0), Err(Ok(Error::Invalid)));
    assert_eq!(w.try_pay(&1, &61), Err(Ok(Error::OverCap)));
    w.pay(&1, &60);
    assert_eq!(e.auths()[0].0, agent);
    assert_eq!(w.try_pay(&1, &10), Err(Ok(Error::WrongOrder)));
    assert_eq!(w.try_pay(&2, &41), Err(Ok(Error::OverBudget)));
    w.pay(&2, &40);
    assert_eq!(t.balance(&vendor), 100);
    assert_eq!(w.try_pay(&3, &1), Err(Ok(Error::OverBudget)));
    w.revoke();
    assert_eq!(e.auths()[0].0, owner);
    assert_eq!(w.try_pay(&3, &1), Err(Ok(Error::Revoked)));
    w.recover();
    assert_eq!(t.balance(&owner), 20);
    assert_eq!(t.balance(&id), 0);
}
