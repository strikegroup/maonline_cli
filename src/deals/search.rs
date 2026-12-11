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

#[derive(Debug, Default)]
pub(super) struct SearchFilters {
    pub(super) company_name: Option<String>,
    pub(super) min_acquisition_price_jpy: Option<i64>,
    pub(super) max_acquisition_price_jpy: Option<i64>,
    pub(super) scheme: Option<Scheme>,
    pub(super) deal_direction: Option<DealDirection>,
    pub(super) area: Option<String>,
}

// 検証後の条件を読み取り専用で渡し、通信層での再検証を不要にする。
#[derive(Debug)]
pub(super) struct SearchCriteria(SearchFilters);

impl SearchCriteria {
    pub(super) fn new(mut filters: SearchFilters) -> anyhow::Result<Self> {
        filters.company_name = normalize_text(filters.company_name)?;
        filters.area = normalize_text(filters.area)?;
        validate_amount_range(
            filters.min_acquisition_price_jpy,
            filters.max_acquisition_price_jpy,
            "--min-acquisition-price-jpy",
            "--max-acquisition-price-jpy",
        )?;
        Ok(Self(filters))
    }

    pub(super) fn filters(&self) -> &SearchFilters {
        &self.0
    }
}

fn normalize_text(value: Option<String>) -> anyhow::Result<Option<String>> {
    value
        .map(|value| {
            let value = value.trim();
            anyhow::ensure!(!value.is_empty(), "value must not be empty");
            Ok(value.to_owned())
        })
        .transpose()
}

fn validate_amount_range(
    min: Option<i64>,
    max: Option<i64>,
    min_name: &str,
    max_name: &str,
) -> anyhow::Result<()> {
    anyhow::ensure!(
        min.is_none_or(|value| value >= 0),
        "{min_name} must be nonnegative"
    );
    anyhow::ensure!(
        max.is_none_or(|value| value >= 0),
        "{max_name} must be nonnegative"
    );
    if let (Some(min), Some(max)) = (min, max) {
        anyhow::ensure!(
            min <= max,
            "{min_name} must be less than or equal to {max_name}"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_names_and_validates_ranges_without_cli_or_http() {
        let criteria = SearchCriteria::new(SearchFilters {
            company_name: Some("  サンプル  株式会社  ".into()),
            min_acquisition_price_jpy: Some(0),
            max_acquisition_price_jpy: Some(i64::MAX),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(
            criteria.filters().company_name.as_deref(),
            Some("サンプル  株式会社")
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
        }
        assert!(
            SearchCriteria::new(SearchFilters {
                area: Some(" ".into()),
                ..Default::default()
            })
            .is_err()
        );
    }
}
