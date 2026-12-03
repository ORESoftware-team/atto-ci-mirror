use ah_platform_conformance::assets::{Metadata, Registry};
use ah_platform_conformance::currencies::{AssetId, Fiat, Network};
use ah_platform_conformance::financial::{IdentifiedMoney, MoneyError, Rounding};

#[test]
fn canonical_money_preserves_identity_across_arithmetic() {
    let ids = [
        AssetId::Fiat(Fiat::Usd),
        AssetId::Fiat(Fiat::Eur),
        AssetId::Fiat(Fiat::Gbp),
        AssetId::Fiat(Fiat::Jpy),
        AssetId::Native(Network::BitcoinMainnet),
        AssetId::Native(Network::BitcoinSignet),
        AssetId::Native(Network::EthereumMainnet),
        AssetId::Native(Network::EthereumSepolia),
    ];
    let mut metadata = Registry::default();
    for id in ids {
        metadata
            .register(id, Metadata::new("TEST", id.decimals()).unwrap())
            .unwrap();
    }
    for id in ids {
        let parsed = AssetId::parse_canonical_key(id.canonical_key()).unwrap();
        let amount = IdentifiedMoney::new(parsed, 125);
        assert_eq!(amount.asset(), id);
        assert_eq!(metadata.get(&id).unwrap().decimals(), id.decimals());
        for other in ids {
            let rhs = IdentifiedMoney::new(other, 25);
            let sum = amount.checked_add(rhs);
            let difference = amount.checked_sub(rhs);
            if id == other {
                assert_eq!(sum, Ok(IdentifiedMoney::new(id, 150)));
                assert_eq!(difference, Ok(IdentifiedMoney::new(id, 100)));
            } else {
                assert_eq!(sum, Err(MoneyError::AssetMismatch));
                assert_eq!(difference, Err(MoneyError::AssetMismatch));
            }
        }
        assert_eq!(
            amount.checked_scale_ratio(1, 2, Rounding::NearestEven),
            Ok(IdentifiedMoney::new(id, 62))
        );
        assert_eq!(
            amount.checked_scale_ratio(1, 2, Rounding::Ceiling),
            Ok(IdentifiedMoney::new(id, 63))
        );
        let min = IdentifiedMoney::new(id, i128::MIN);
        assert_eq!(
            min.checked_scale_ratio(i128::MAX, i128::MAX, Rounding::Floor),
            Ok(min)
        );
    }
}
