// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Scheme {
    StockTransfer,
    BusinessTransfer,
    ShareExchange,
    ShareTransfer,
    ShareDelivery,
    Merger,
    CompanySplit,
    ThirdPartyAllotment,
    Undecided,
    Other,
}

impl Scheme {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::StockTransfer => "株式譲渡",
            Self::BusinessTransfer => "事業譲渡",
            Self::ShareExchange => "株式交換",
            Self::ShareTransfer => "株式移転",
            Self::ShareDelivery => "株式交付",
            Self::Merger => "合併",
            Self::CompanySplit => "会社分割",
            Self::ThirdPartyAllotment => "第三者割当増資",
            Self::Undecided => "未定",
            Self::Other => "その他",
        }
    }
}

impl std::str::FromStr for Scheme {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "株式譲渡" => Ok(Self::StockTransfer),
            "事業譲渡" => Ok(Self::BusinessTransfer),
            "株式交換" => Ok(Self::ShareExchange),
            "株式移転" => Ok(Self::ShareTransfer),
            "株式交付" => Ok(Self::ShareDelivery),
            "合併" => Ok(Self::Merger),
            "会社分割" => Ok(Self::CompanySplit),
            "第三者割当増資" => Ok(Self::ThirdPartyAllotment),
            "未定" => Ok(Self::Undecided),
            "その他" => Ok(Self::Other),
            _ => Err("must be one of: 株式譲渡, 事業譲渡, 株式交換, 株式移転, 株式交付, 合併, 会社分割, 第三者割当増資, 未定, その他".into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum DealDirection {
    Domestic,
    Outbound,
    Inbound,
}

impl DealDirection {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Domestic => "国内案件",
            Self::Outbound => "アウトバウンド",
            Self::Inbound => "インバウンド",
        }
    }
}

impl std::str::FromStr for DealDirection {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "国内案件" => Ok(Self::Domestic),
            "アウトバウンド" => Ok(Self::Outbound),
            "インバウンド" => Ok(Self::Inbound),
            _ => Err("must be one of: 国内案件, アウトバウンド, インバウンド".into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum IndustryRelationship {
    Same,
    Different,
    Unknown,
}

impl IndustryRelationship {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Same => "同業種",
            Self::Different => "異業種",
            Self::Unknown => "区分不明",
        }
    }
}

impl std::str::FromStr for IndustryRelationship {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "同業種" => Ok(Self::Same),
            "異業種" => Ok(Self::Different),
            "区分不明" => Ok(Self::Unknown),
            _ => Err("must be one of: 同業種, 異業種, 区分不明".into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PartyRole {
    Buyer,
    Target,
    Seller,
}

impl PartyRole {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Buyer => "買い手",
            Self::Target => "対象企業・事業",
            Self::Seller => "売り手",
        }
    }
}

impl std::str::FromStr for PartyRole {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "買い手" => Ok(Self::Buyer),
            "対象企業・事業" => Ok(Self::Target),
            "売り手" => Ok(Self::Seller),
            _ => Err("must be one of: 買い手, 対象企業・事業, 売り手".into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SubScheme {
    Tob,
    Mbo,
}

impl SubScheme {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Tob => "TOB",
            Self::Mbo => "MBO",
        }
    }
}

impl std::str::FromStr for SubScheme {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.trim() {
            "TOB" => Ok(Self::Tob),
            "MBO" => Ok(Self::Mbo),
            _ => Err("must be one of: TOB, MBO".into()),
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) enum SubSchemeFilter {
    #[default]
    Any,
    AllOf(Vec<SubScheme>),
    Unclassified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct DisclosedDate(chrono::NaiveDate);

impl std::str::FromStr for DisclosedDate {
    type Err = String;
    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();
        let valid_format = value.len() == 10
            && value.bytes().enumerate().all(|(index, byte)| {
                if index == 4 || index == 7 {
                    byte == b'-'
                } else {
                    byte.is_ascii_digit()
                }
            });
        if !valid_format {
            return Err("date must be YYYY-MM-DD".into());
        }
        chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map(Self)
            .map_err(|_| "date must be a valid calendar date".into())
    }
}

impl std::fmt::Display for DisclosedDate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Default)]
pub(super) struct SearchFilters {
    pub(super) company_name: Option<String>,
    pub(super) buyer: Option<String>,
    pub(super) target: Option<String>,
    pub(super) seller: Option<String>,
    pub(super) keyword: Option<String>,
    pub(super) disclosed_from: Option<DisclosedDate>,
    pub(super) disclosed_to: Option<DisclosedDate>,
    pub(super) disclosed_months: Vec<u8>,
    pub(super) min_acquisition_price_jpy: Option<i64>,
    pub(super) max_acquisition_price_jpy: Option<i64>,
    pub(super) min_transaction_value_jpy: Option<i64>,
    pub(super) max_transaction_value_jpy: Option<i64>,
    pub(super) schemes: Vec<Scheme>,
    pub(super) sub_schemes: SubSchemeFilter,
    pub(super) industry_relationships: Vec<IndustryRelationship>,
    pub(super) deal_directions: Vec<DealDirection>,
    pub(super) areas: Vec<String>,
    pub(super) industries: Vec<String>,
    pub(super) party_role: Option<PartyRole>,
}

// 検証後の条件を読み取り専用で渡し、通信層での再検証を不要にする。
#[derive(Debug)]
pub(super) struct SearchCriteria(SearchFilters);

impl SearchCriteria {
    pub(super) fn new(mut filters: SearchFilters) -> anyhow::Result<Self> {
        filters.company_name = normalize_text(filters.company_name)?;
        filters.buyer = normalize_text(filters.buyer)?;
        filters.target = normalize_text(filters.target)?;
        filters.seller = normalize_text(filters.seller)?;
        filters.keyword = normalize_text(filters.keyword)?;
        filters.areas = filters
            .areas
            .into_iter()
            .map(normalize_value)
            .collect::<anyhow::Result<_>>()?;
        filters.industries = filters
            .industries
            .into_iter()
            .map(normalize_value)
            .collect::<anyhow::Result<_>>()?;
        validate_amount_range(
            filters.min_acquisition_price_jpy,
            filters.max_acquisition_price_jpy,
            "acquisition price",
        )?;
        validate_amount_range(
            filters.min_transaction_value_jpy,
            filters.max_transaction_value_jpy,
            "transaction value",
        )?;
        if let (Some(from), Some(to)) = (filters.disclosed_from, filters.disclosed_to) {
            anyhow::ensure!(from <= to, "disclosure start date must not exceed end date");
        }
        anyhow::ensure!(
            filters
                .disclosed_months
                .iter()
                .all(|month| (1..=12).contains(month)),
            "disclosure month must be between 1 and 12"
        );
        if let SubSchemeFilter::AllOf(values) = &filters.sub_schemes {
            anyhow::ensure!(
                !values.is_empty(),
                "sub-schemes must include at least one classification"
            );
        }
        anyhow::ensure!(
            filters.party_role.is_none()
                || !filters.areas.is_empty()
                || !filters.industries.is_empty(),
            "party role requires area or industry"
        );
        Ok(Self(filters))
    }

    pub(super) fn filters(&self) -> &SearchFilters {
        &self.0
    }
}

fn normalize_text(value: Option<String>) -> anyhow::Result<Option<String>> {
    value.map(normalize_value).transpose()
}

fn normalize_value(value: String) -> anyhow::Result<String> {
    let value = value.trim();
    anyhow::ensure!(!value.is_empty(), "value must not be empty");
    Ok(value.to_owned())
}

fn validate_amount_range(min: Option<i64>, max: Option<i64>, name: &str) -> anyhow::Result<()> {
    anyhow::ensure!(
        min.is_none_or(|value| value >= 0),
        "minimum {name} must be nonnegative"
    );
    anyhow::ensure!(
        max.is_none_or(|value| value >= 0),
        "maximum {name} must be nonnegative"
    );
    if let (Some(min), Some(max)) = (min, max) {
        anyhow::ensure!(min <= max, "minimum {name} must not exceed maximum {name}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_require_exact_format_and_real_calendar_days() {
        for value in ["2024-02-29", "2000-02-29", "2026-01-01", "2026-12-31"] {
            let date: DisclosedDate = value.parse().unwrap();
            assert_eq!(date.to_string(), value);
        }
        for value in [
            "2026-02-29",
            "2100-02-29",
            "2026-04-31",
            "2026-00-01",
            "2026-01-00",
            "2026-1-01",
            "26-01-01",
            "2026-01-01T00:00:00",
            "２０２６-01-01",
        ] {
            assert!(value.parse::<DisclosedDate>().is_err(), "{value}");
        }
    }

    #[test]
    fn validates_inclusive_and_one_sided_ranges() {
        let day = "2024-02-29".parse().unwrap();
        for (from, to) in [(Some(day), Some(day)), (Some(day), None), (None, Some(day))] {
            SearchCriteria::new(SearchFilters {
                disclosed_from: from,
                disclosed_to: to,
                min_acquisition_price_jpy: Some(0),
                max_acquisition_price_jpy: Some(i64::MAX),
                min_transaction_value_jpy: Some(0),
                max_transaction_value_jpy: Some(0),
                ..Default::default()
            })
            .unwrap();
        }
        assert!(
            SearchCriteria::new(SearchFilters {
                disclosed_from: Some("2026-12-31".parse().unwrap()),
                disclosed_to: Some("2026-01-01".parse().unwrap()),
                ..Default::default()
            })
            .is_err()
        );
        for (min, max) in [(Some(-1), None), (None, Some(-1)), (Some(2), Some(1))] {
            assert!(
                SearchCriteria::new(SearchFilters {
                    min_acquisition_price_jpy: min,
                    max_acquisition_price_jpy: max,
                    ..Default::default()
                })
                .is_err()
            );
            assert!(
                SearchCriteria::new(SearchFilters {
                    min_transaction_value_jpy: min,
                    max_transaction_value_jpy: max,
                    ..Default::default()
                })
                .is_err()
            );
        }
    }

    #[test]
    fn normalizes_every_free_text_filter_without_changing_internal_spaces() {
        let criteria = SearchCriteria::new(SearchFilters {
            company_name: Some("  サンプル  株式会社  ".into()),
            buyer: Some(" 買い手 ".into()),
            target: Some(" 対象 ".into()),
            seller: Some(" 売り手 ".into()),
            keyword: Some(" 子会社 化 ".into()),
            areas: vec![" 東京都 ".into()],
            industries: vec![" 機械 ".into()],
            ..Default::default()
        })
        .unwrap();
        let filters = criteria.filters();
        assert_eq!(filters.company_name.as_deref(), Some("サンプル  株式会社"));
        assert_eq!(filters.buyer.as_deref(), Some("買い手"));
        assert_eq!(filters.target.as_deref(), Some("対象"));
        assert_eq!(filters.seller.as_deref(), Some("売り手"));
        assert_eq!(filters.keyword.as_deref(), Some("子会社 化"));
        assert_eq!(filters.areas, ["東京都"]);
        assert_eq!(filters.industries, ["機械"]);
        for filters in [
            SearchFilters {
                company_name: Some(" ".into()),
                ..Default::default()
            },
            SearchFilters {
                buyer: Some(" ".into()),
                ..Default::default()
            },
            SearchFilters {
                target: Some(" ".into()),
                ..Default::default()
            },
            SearchFilters {
                seller: Some(" ".into()),
                ..Default::default()
            },
            SearchFilters {
                keyword: Some(" ".into()),
                ..Default::default()
            },
            SearchFilters {
                areas: vec![" ".into()],
                ..Default::default()
            },
            SearchFilters {
                industries: vec![" ".into()],
                ..Default::default()
            },
        ] {
            assert!(SearchCriteria::new(filters).is_err());
        }
    }

    #[test]
    fn validates_party_scope_months_and_explicit_sub_scheme_selection() {
        for role in [PartyRole::Buyer, PartyRole::Target, PartyRole::Seller] {
            assert!(
                SearchCriteria::new(SearchFilters {
                    party_role: Some(role),
                    ..Default::default()
                })
                .is_err()
            );
            for (areas, industries) in [
                (vec!["東京都".into()], vec![]),
                (vec![], vec!["機械".into()]),
            ] {
                SearchCriteria::new(SearchFilters {
                    party_role: Some(role),
                    areas,
                    industries,
                    ..Default::default()
                })
                .unwrap();
            }
        }
        SearchCriteria::new(SearchFilters {
            disclosed_months: vec![1, 12],
            ..Default::default()
        })
        .unwrap();
        for month in [0, 13] {
            assert!(
                SearchCriteria::new(SearchFilters {
                    disclosed_months: vec![month],
                    ..Default::default()
                })
                .is_err()
            );
        }
        assert!(
            SearchCriteria::new(SearchFilters {
                sub_schemes: SubSchemeFilter::AllOf(vec![]),
                ..Default::default()
            })
            .is_err()
        );
    }
}
