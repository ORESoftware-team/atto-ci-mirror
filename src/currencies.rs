#![forbid(unsafe_code)]

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Fiat {
    Usd,
    Eur,
    Gbp,
    Jpy,
}

impl Fiat {
    pub const fn code(self) -> &'static str {
        match self {
            Self::Usd => "USD",
            Self::Eur => "EUR",
            Self::Gbp => "GBP",
            Self::Jpy => "JPY",
        }
    }

    pub const fn decimals(self) -> u8 {
        match self {
            Self::Usd | Self::Eur | Self::Gbp => 2,
            Self::Jpy => 0,
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        match code {
            "USD" => Some(Self::Usd),
            "EUR" => Some(Self::Eur),
            "GBP" => Some(Self::Gbp),
            "JPY" => Some(Self::Jpy),
            _ => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum Network {
    BitcoinMainnet,
    BitcoinSignet,
    EthereumMainnet,
    EthereumSepolia,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub enum AssetId {
    Fiat(Fiat),
    Native(Network),
}

impl AssetId {
    pub const fn decimals(self) -> u8 {
        match self {
            Self::Fiat(fiat) => fiat.decimals(),
            Self::Native(Network::BitcoinMainnet | Network::BitcoinSignet) => 8,
            Self::Native(Network::EthereumMainnet | Network::EthereumSepolia) => 18,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fiat_codes_are_exact_and_round_trip() {
        for f in [Fiat::Usd, Fiat::Eur, Fiat::Gbp, Fiat::Jpy] {
            assert_eq!(Fiat::parse(f.code()), Some(f));
        }
        assert_eq!(Fiat::parse("usd"), None);
        assert_eq!(Fiat::parse("USDC"), None);
        assert_eq!(Fiat::Jpy.decimals(), 0);
    }

    #[test]
    fn network_identity_does_not_collapse_test_assets_into_mainnet() {
        let live = AssetId::Native(Network::BitcoinMainnet);
        let test = AssetId::Native(Network::BitcoinSignet);
        assert_ne!(live, test);
        assert_eq!(live.decimals(), 8);
        assert_eq!(AssetId::Native(Network::EthereumSepolia).decimals(), 18);
    }
}

impl AssetId {
    /// Stable, exact, namespace-qualified identifier for the closed v1 registry.
    pub const fn canonical_key(self) -> &'static str {
        match self {
            Self::Fiat(Fiat::Usd) => "fiat:USD",
            Self::Fiat(Fiat::Eur) => "fiat:EUR",
            Self::Fiat(Fiat::Gbp) => "fiat:GBP",
            Self::Fiat(Fiat::Jpy) => "fiat:JPY",
            Self::Native(Network::BitcoinMainnet) => "native:bitcoin:mainnet",
            Self::Native(Network::BitcoinSignet) => "native:bitcoin:signet",
            Self::Native(Network::EthereumMainnet) => "native:ethereum:mainnet",
            Self::Native(Network::EthereumSepolia) => "native:ethereum:sepolia",
        }
    }

    /// No aliases, case folding, normalization, or fallback to a display ticker.
    pub fn parse_canonical_key(key: &str) -> Option<Self> {
        match key {
            "fiat:USD" => Some(Self::Fiat(Fiat::Usd)),
            "fiat:EUR" => Some(Self::Fiat(Fiat::Eur)),
            "fiat:GBP" => Some(Self::Fiat(Fiat::Gbp)),
            "fiat:JPY" => Some(Self::Fiat(Fiat::Jpy)),
            "native:bitcoin:mainnet" => Some(Self::Native(Network::BitcoinMainnet)),
            "native:bitcoin:signet" => Some(Self::Native(Network::BitcoinSignet)),
            "native:ethereum:mainnet" => Some(Self::Native(Network::EthereumMainnet)),
            "native:ethereum:sepolia" => Some(Self::Native(Network::EthereumSepolia)),
            _ => None,
        }
    }
}

#[cfg(test)]
mod canonical_tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn all_v1_keys_are_unique_exact_and_round_trip() {
        let vectors = [
            (AssetId::Fiat(Fiat::Usd), "fiat:USD", 2),
            (AssetId::Fiat(Fiat::Eur), "fiat:EUR", 2),
            (AssetId::Fiat(Fiat::Gbp), "fiat:GBP", 2),
            (AssetId::Fiat(Fiat::Jpy), "fiat:JPY", 0),
            (
                AssetId::Native(Network::BitcoinMainnet),
                "native:bitcoin:mainnet",
                8,
            ),
            (
                AssetId::Native(Network::BitcoinSignet),
                "native:bitcoin:signet",
                8,
            ),
            (
                AssetId::Native(Network::EthereumMainnet),
                "native:ethereum:mainnet",
                18,
            ),
            (
                AssetId::Native(Network::EthereumSepolia),
                "native:ethereum:sepolia",
                18,
            ),
        ];
        let mut keys = BTreeSet::new();
        for (asset, key, decimals) in vectors {
            assert!(keys.insert(key));
            assert_eq!(asset.canonical_key(), key);
            assert_eq!(AssetId::parse_canonical_key(key), Some(asset));
            assert_eq!(asset.decimals(), decimals);
            for end in 0..key.len() {
                assert_eq!(AssetId::parse_canonical_key(&key[..end]), None);
            }
            assert_eq!(AssetId::parse_canonical_key(&format!("{key} ")), None);
        }
        assert_eq!(keys.len(), 8);
    }

    #[test]
    fn rejects_ambiguous_unknown_and_noncanonical_keys() {
        for key in [
            "",
            "USD",
            "BTC",
            "ETH",
            "fiat:usd",
            "fiat:USDC",
            " fiat:USD",
            "fiat:USD\0",
            "fiat:ＵＳＤ",
            "native:bitcoin",
            "native:ethereum:unknown",
            "native:Bitcoin:mainnet",
            "native:bitcoin:testnet",
            "token:ethereum:mainnet",
        ] {
            assert_eq!(AssetId::parse_canonical_key(key), None);
        }
    }
}
