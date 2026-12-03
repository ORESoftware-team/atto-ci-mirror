use ah_platform_conformance::assets::{Error, Metadata, Registry};
use ah_platform_conformance::currencies::{AssetId, Fiat, Network};
use ah_platform_conformance::financial::{Asset, Money};

// Transitional test-only mapping. A legacy Bitcoin amount lacks network identity.
fn fiat_identity(money: Money) -> Option<AssetId> {
    let fiat = match money.asset() {
        Asset::Usd => Fiat::Usd,
        Asset::Eur => Fiat::Eur,
        Asset::Gbp => Fiat::Gbp,
        Asset::Jpy => Fiat::Jpy,
        Asset::Bitcoin => return None,
    };
    Some(AssetId::Fiat(fiat))
}

#[test]
fn fiat_identity_precision_and_signed_minor_units_agree() {
    for asset in [Asset::Usd, Asset::Eur, Asset::Gbp, Asset::Jpy] {
        for minor in [i128::MIN, -1, 0, 1, i128::MAX] {
            let money = Money::new(asset, minor);
            let id = fiat_identity(money).unwrap();
            assert_eq!(id.decimals(), asset.decimals());
            assert_eq!(AssetId::parse_canonical_key(id.canonical_key()), Some(id));
            assert_eq!(money.minor(), minor);
        }
    }
    assert_eq!(fiat_identity(Money::new(Asset::Bitcoin, 1)), None);
}

#[test]
fn canonical_registry_retains_distinct_networks_and_rejects_conflicts() {
    let mut registry = Registry::default();
    let ids = [
        (AssetId::Fiat(Fiat::Usd), "USD"),
        (AssetId::Fiat(Fiat::Eur), "EUR"),
        (AssetId::Fiat(Fiat::Gbp), "GBP"),
        (AssetId::Fiat(Fiat::Jpy), "JPY"),
        (AssetId::Native(Network::BitcoinMainnet), "BTC"),
        (AssetId::Native(Network::BitcoinSignet), "BTC"),
        (AssetId::Native(Network::EthereumMainnet), "ETH"),
        (AssetId::Native(Network::EthereumSepolia), "ETH"),
    ];
    for (id, symbol) in ids {
        let meta = Metadata::new(symbol, id.decimals()).unwrap();
        assert_eq!(registry.register(id, meta.clone()), Ok(()));
        assert_eq!(registry.register(id, meta.clone()), Ok(()));
        assert_eq!(
            registry.register(id, Metadata::new(symbol, id.decimals() + 1).unwrap()),
            Err(Error::MetadataConflict)
        );
        assert_eq!(registry.get(&id), Some(&meta));
    }
    for (left, _) in ids {
        for (right, _) in ids {
            assert_eq!(left == right, left.canonical_key() == right.canonical_key());
        }
    }
    for (id, symbol) in ids {
        let key = id.canonical_key();
        let decoded = AssetId::parse_canonical_key(key).unwrap();
        let metadata = registry.get(&decoded).unwrap();
        assert_eq!(metadata.symbol(), symbol);
        assert_eq!(metadata.decimals(), id.decimals());
        assert!(AssetId::parse_canonical_key(symbol).is_none());
    }
}
