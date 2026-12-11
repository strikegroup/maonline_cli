// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use anyhow::Context;

use super::search::{
    DealDirection, DisclosedDate, IndustryRelationship, PartyRole, Scheme, SearchCriteria,
    SearchFilters, SubScheme, SubSchemeFilter,
};

#[derive(clap::Args, Debug)]
pub struct DealsArgs {
    #[command(flatten)]
    pagination: crate::pagination::Pagination,
    #[arg(long = "company", short = 'c', value_name = "COMPANY_NAME", value_parser = crate::input::non_empty, help = "買い手・対象・売り手の企業名で曖昧検索します")]
    company_name: Option<String>,
    #[arg(long, value_parser = crate::input::non_empty, help = "買い手の企業名で曖昧検索します")]
    buyer: Option<String>,
    #[arg(long, value_parser = crate::input::non_empty, help = "対象企業・事業の名称で曖昧検索します")]
    target: Option<String>,
    #[arg(long, value_parser = crate::input::non_empty, help = "売り手の企業名で曖昧検索します")]
    seller: Option<String>,
    #[arg(long, value_parser = crate::input::non_empty, help = "当事者名・証券コード・案件タイトルなどで検索します")]
    keyword: Option<String>,
    #[arg(long, help = "公表日の開始日を指定します（YYYY-MM-DD、当日を含む）")]
    disclosed_from: Option<DisclosedDate>,
    #[arg(long, help = "公表日の終了日を指定します（YYYY-MM-DD、当日を含む）")]
    disclosed_to: Option<DisclosedDate>,
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=12), help = "公表月を指定します（1〜12、繰り返し指定でOR）")]
    disclosed_month: Vec<u8>,
    #[arg(long, value_name = "YEN", value_parser = clap::value_parser!(i64).range(0..), help = "取得価額の下限を円単位で指定します")]
    min_acquisition_price_jpy: Option<i64>,
    #[arg(long, value_name = "YEN", value_parser = clap::value_parser!(i64).range(0..), help = "取得価額の上限を円単位で指定します")]
    max_acquisition_price_jpy: Option<i64>,
    #[arg(long, value_name = "YEN", value_parser = clap::value_parser!(i64).range(0..), help = "取引総額の下限を円単位で指定します")]
    min_transaction_value_jpy: Option<i64>,
    #[arg(long, value_name = "YEN", value_parser = clap::value_parser!(i64).range(0..), help = "取引総額の上限を円単位で指定します")]
    max_transaction_value_jpy: Option<i64>,
    #[arg(
        long,
        short = 's',
        help = "スキーム名で絞り込みます（繰り返し指定でOR）"
    )]
    scheme: Vec<Scheme>,
    #[arg(
        long,
        conflicts_with = "no_sub_schemes",
        help = "TOB・MBOで絞り込みます（繰り返し指定でAND）"
    )]
    sub_scheme: Vec<SubScheme>,
    #[arg(long, help = "追加分類の記録がない案件に絞り込みます")]
    no_sub_schemes: bool,
    #[arg(
        long,
        help = "同業種・異業種・区分不明で絞り込みます（繰り返し指定でOR）"
    )]
    industry_relationship: Vec<IndustryRelationship>,
    #[arg(
        long,
        short = 'd',
        help = "国内案件・アウトバウンド・インバウンドで絞り込みます（繰り返し指定でOR）"
    )]
    deal_direction: Vec<DealDirection>,
    #[arg(long, short = 'a', value_parser = crate::input::non_empty, help = "当事者の所在地名で絞り込みます（繰り返し指定でOR）")]
    area: Vec<String>,
    #[arg(long, value_parser = crate::input::non_empty, help = "当事者の業種中分類名で絞り込みます（繰り返し指定でOR）")]
    industry: Vec<String>,
    #[arg(
        long,
        help = "所在地・業種の対象を指定します（買い手、対象企業・事業、売り手）"
    )]
    party_role: Option<PartyRole>,
    #[arg(
        long,
        short = 'k',
        value_name = "API_KEY",
        help = "API キーを明示的に指定する場合"
    )]
    key: Option<String>,
}

impl DealsArgs {
    fn into_search(
        self,
    ) -> anyhow::Result<(
        SearchCriteria,
        crate::pagination::Pagination,
        Option<String>,
    )> {
        self.pagination.validate()?;
        let sub_schemes = if self.no_sub_schemes {
            SubSchemeFilter::Unclassified
        } else if self.sub_scheme.is_empty() {
            SubSchemeFilter::Any
        } else {
            SubSchemeFilter::AllOf(self.sub_scheme)
        };
        let criteria = SearchCriteria::new(SearchFilters {
            company_name: self.company_name,
            buyer: self.buyer,
            target: self.target,
            seller: self.seller,
            keyword: self.keyword,
            disclosed_from: self.disclosed_from,
            disclosed_to: self.disclosed_to,
            disclosed_months: self.disclosed_month,
            min_acquisition_price_jpy: self.min_acquisition_price_jpy,
            max_acquisition_price_jpy: self.max_acquisition_price_jpy,
            min_transaction_value_jpy: self.min_transaction_value_jpy,
            max_transaction_value_jpy: self.max_transaction_value_jpy,
            schemes: self.scheme,
            industry_relationships: self.industry_relationship,
            deal_directions: self.deal_direction,
            areas: self.area,
            industries: self.industry,
            party_role: self.party_role,
            sub_schemes,
        })?;
        Ok((criteria, self.pagination, self.key))
    }
}

#[derive(clap::Args, Debug)]
pub struct DealArgs {
    #[arg(value_name = "ID", value_parser = clap::value_parser!(i64).range(1..),
        help = "検索結果に含まれる案件ID")]
    id: i64,
    #[arg(
        long,
        short = 'k',
        value_name = "API_KEY",
        help = "API キーを明示的に指定する場合"
    )]
    key: Option<String>,
}

pub async fn run_detail(args: DealArgs) -> anyhow::Result<()> {
    let api_key = crate::app_config::resolve_api_key(args.key.as_deref())
        .context("failed to resolve M&A Online API key")?;
    let deal = super::requester::request_deal(args.id, &api_key)
        .await
        .context("failed to request deal details")?;
    println!(
        "{}",
        serde_json::to_string_pretty(&deal).context("failed to serialize deal details to JSON")?
    );
    Ok(())
}

pub async fn run(args: DealsArgs) -> anyhow::Result<()> {
    let (criteria, pagination, key) = args.into_search()?;
    let api_key = crate::app_config::resolve_api_key(key.as_deref())
        .context("failed to resolve M&A Online API key")?;
    let deals = super::requester::request_deals(&criteria, pagination, &api_key)
        .await
        .context("failed to request M&A data")?;
    println!(
        "{}",
        serde_json::to_string_pretty(&deals).context("failed to serialize M&A data to JSON")?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[derive(Debug, Parser)]
    struct TestCli {
        #[command(flatten)]
        args: DealsArgs,
    }

    #[test]
    fn parses_repeated_filters_into_typed_search_criteria() {
        let cli = TestCli::try_parse_from([
            "maonline",
            "--company",
            " サンプル ",
            "--buyer",
            " 買い手 ",
            "--target",
            "対象",
            "--seller",
            "売り手",
            "--keyword",
            " 子会社化 ",
            "--disclosed-from",
            "2024-02-29",
            "--disclosed-to",
            "2026-12-31",
            "--disclosed-month",
            "2",
            "--disclosed-month",
            "12",
            "--scheme",
            "合併",
            "--scheme",
            "事業譲渡",
            "--deal-direction",
            "国内案件",
            "--deal-direction",
            "インバウンド",
            "--industry-relationship",
            "異業種",
            "--industry-relationship",
            "区分不明",
            "--sub-scheme",
            "TOB",
            "--sub-scheme",
            "MBO",
            "--area",
            "東京都",
            "--area",
            "大阪府",
            "--industry",
            "機械",
            "--industry",
            "鉱業",
            "--party-role",
            "対象企業・事業",
            "--min-acquisition-price-jpy",
            "10000000000",
            "--max-acquisition-price-jpy",
            "9223372036854775807",
            "--min-transaction-value-jpy",
            "0",
            "--max-transaction-value-jpy",
            "9223372036854775807",
        ])
        .unwrap();
        let (criteria, pagination, _) = cli.args.into_search().unwrap();
        let filters = criteria.filters();
        assert_eq!(pagination.per_page, 50);
        assert_eq!(pagination.page, 1);
        assert_eq!(filters.company_name.as_deref(), Some("サンプル"));
        assert_eq!(filters.buyer.as_deref(), Some("買い手"));
        assert_eq!(filters.schemes, [Scheme::Merger, Scheme::BusinessTransfer]);
        assert_eq!(
            filters.deal_directions,
            [DealDirection::Domestic, DealDirection::Inbound]
        );
        assert_eq!(
            filters.industry_relationships,
            [
                IndustryRelationship::Different,
                IndustryRelationship::Unknown
            ]
        );
        assert_eq!(filters.disclosed_months, [2, 12]);
        assert_eq!(filters.areas, ["東京都", "大阪府"]);
        assert_eq!(filters.industries, ["機械", "鉱業"]);
        assert_eq!(filters.party_role, Some(PartyRole::Target));
        assert_eq!(
            filters.sub_schemes,
            SubSchemeFilter::AllOf(vec![SubScheme::Tob, SubScheme::Mbo])
        );
        assert_eq!(filters.min_acquisition_price_jpy, Some(10_000_000_000));
        assert_eq!(filters.max_acquisition_price_jpy, Some(i64::MAX));
        assert_eq!(filters.max_transaction_value_jpy, Some(i64::MAX));
    }

    #[test]
    fn distinguishes_unspecified_and_unclassified_sub_schemes() {
        for (args, expected) in [
            (vec!["maonline"], SubSchemeFilter::Any),
            (
                vec!["maonline", "--no-sub-schemes"],
                SubSchemeFilter::Unclassified,
            ),
        ] {
            let (criteria, _, _) = TestCli::try_parse_from(args)
                .unwrap()
                .args
                .into_search()
                .unwrap();
            assert_eq!(criteria.filters().sub_schemes, expected);
        }
        assert!(
            TestCli::try_parse_from(["maonline", "--sub-scheme", "TOB", "--no-sub-schemes"])
                .is_err()
        );
    }
}
