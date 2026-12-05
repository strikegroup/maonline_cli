// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use anyhow::Context;
use serde::Deserialize;
use serde_json::{Map, Value};

use crate::{api_client::ApiClient, app_config, input::non_empty, pagination::Pagination};

// Keep additional public fields, including fields supplied only by the detail endpoint.
type Deal = Map<String, Value>;

#[derive(Deserialize)]
struct Page {
    data: Vec<Deal>,
    meta: PageMeta,
}

#[derive(Deserialize)]
struct PageMeta {
    next_page: Option<u32>,
}

#[derive(Debug, clap::Args)]
pub(crate) struct DealsArgs {
    #[command(flatten)]
    pagination: Pagination,
    /// 当事者の企業名で検索します
    #[arg(long, value_parser = non_empty)]
    company_name: Option<String>,
    /// タイトル、企業名、証券コードなどに含まれる語を検索します
    #[arg(long, value_parser = non_empty)]
    keyword: Option<String>,
    /// 買い手の名称を指定します
    #[arg(long, value_parser = non_empty)]
    buyer: Option<String>,
    /// 売り手の名称を指定します
    #[arg(long, value_parser = non_empty)]
    seller: Option<String>,
    /// 対象企業・事業の名称を指定します
    #[arg(long, value_parser = non_empty)]
    target: Option<String>,
    /// 開示日の下限（YYYY-MM-DD）
    #[arg(long, value_parser = non_empty)]
    disclosed_from: Option<String>,
    /// 開示日の上限（YYYY-MM-DD）
    #[arg(long, value_parser = non_empty)]
    disclosed_to: Option<String>,
    /// 開示月（1〜12）。複数指定でいずれかに一致
    #[arg(long, value_parser = clap::value_parser!(u8).range(1..=12))]
    disclosed_month: Vec<u8>,
    /// 買収金額の下限（円）
    #[arg(long)]
    min_acquisition_price_jpy: Option<u64>,
    /// 買収金額の上限（円）
    #[arg(long)]
    max_acquisition_price_jpy: Option<u64>,
    /// 取引総額の下限（円）
    #[arg(long)]
    min_transaction_value_jpy: Option<u64>,
    /// 取引総額の上限（円）
    #[arg(long)]
    max_transaction_value_jpy: Option<u64>,
    /// 主スキーム名（例：株式譲渡）。複数指定でいずれかに一致
    #[arg(long, value_parser = non_empty)]
    scheme: Vec<String>,
    /// サブスキーム名（TOB、MBO）。複数指定で全条件に一致
    #[arg(long = "sub-scheme", value_name = "NAME", value_parser = non_empty)]
    sub_schemes: Vec<String>,
    /// サブスキームが設定されていない案件を検索します
    #[arg(long, conflicts_with = "sub_schemes")]
    no_sub_schemes: bool,
    /// 当事者の業種の関係（同業種、異業種、区分不明）。複数指定でいずれかに一致
    #[arg(long, value_parser = non_empty)]
    industry_relationship: Vec<String>,
    /// 国内外区分（国内案件、アウトバウンド、インバウンド）。複数指定でいずれかに一致
    #[arg(long, value_parser = non_empty)]
    deal_direction: Vec<String>,
    /// 当事者の所在地（例：東京都）。複数指定でいずれかに一致
    #[arg(long, value_parser = non_empty)]
    area: Vec<String>,
    /// 業種の中分類名（例：医薬品）。複数指定でいずれかに一致
    #[arg(long, value_parser = non_empty)]
    industry: Vec<String>,
    /// 所在地・業種を照合する当事者（買い手、対象企業・事業、売り手）
    #[arg(long, value_parser = non_empty)]
    party_role: Option<String>,
    /// API キーを明示的に指定する場合
    #[arg(long, short = 'k', value_name = "API_KEY")]
    key: Option<String>,
}

#[derive(Debug, clap::Args)]
pub(crate) struct DetailArgs {
    /// 案件検索で返った数値 ID
    #[arg(value_name = "ID", value_parser = clap::value_parser!(u64).range(1..))]
    id: u64,
    /// API キーを明示的に指定する場合
    #[arg(long, short = 'k', value_name = "API_KEY")]
    key: Option<String>,
}

impl DealsArgs {
    fn query(&self, page: u32) -> Vec<(&'static str, String)> {
        let mut params = vec![
            ("page", page.to_string()),
            ("per_page", self.pagination.per_page().to_string()),
        ];
        for (name, value) in [
            ("company_name", &self.company_name),
            ("keyword", &self.keyword),
            ("buyer", &self.buyer),
            ("seller", &self.seller),
            ("target", &self.target),
            ("disclosed_from", &self.disclosed_from),
            ("disclosed_to", &self.disclosed_to),
            ("party_role", &self.party_role),
        ] {
            if let Some(value) = value {
                params.push((name, value.clone()));
            }
        }
        for (name, value) in [
            ("min_acquisition_price_jpy", self.min_acquisition_price_jpy),
            ("max_acquisition_price_jpy", self.max_acquisition_price_jpy),
            ("min_transaction_value_jpy", self.min_transaction_value_jpy),
            ("max_transaction_value_jpy", self.max_transaction_value_jpy),
        ] {
            if let Some(value) = value {
                params.push((name, value.to_string()));
            }
        }
        for (name, values) in [
            ("scheme[]", &self.scheme),
            ("industry_relationship[]", &self.industry_relationship),
            ("deal_direction[]", &self.deal_direction),
            ("area[]", &self.area),
            ("industry[]", &self.industry),
            ("sub_schemes[]", &self.sub_schemes),
        ] {
            params.extend(values.iter().cloned().map(|value| (name, value)));
        }
        params.extend(
            self.disclosed_month
                .iter()
                .map(|month| ("disclosed_month[]", month.to_string())),
        );
        if self.no_sub_schemes {
            params.push(("sub_schemes[]", String::new()));
        }
        params
    }

    async fn search(&self, client: &ApiClient) -> anyhow::Result<Vec<Deal>> {
        Ok(client
            .get_pages::<Page, Deal>(
                "v2/deals",
                self.pagination,
                |page| self.query(page),
                |page| (page.data, page.meta.next_page),
            )
            .await?)
    }
}

pub(crate) async fn run(args: DealsArgs) -> anyhow::Result<()> {
    args.pagination.validate()?;
    for (min, max, name) in [
        (
            args.min_acquisition_price_jpy,
            args.max_acquisition_price_jpy,
            "acquisition-price-jpy",
        ),
        (
            args.min_transaction_value_jpy,
            args.max_transaction_value_jpy,
            "transaction-value-jpy",
        ),
    ] {
        if let (Some(min), Some(max)) = (min, max) {
            anyhow::ensure!(
                min <= max,
                "--min-{name} must be less than or equal to --max-{name}"
            );
        }
    }
    let key = app_config::resolve_api_key(args.key.as_deref())?;
    let result = args
        .search(&ApiClient::new(&key)?)
        .await
        .context("failed to search deals")?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

async fn fetch_detail(client: &ApiClient, id: u64) -> anyhow::Result<Deal> {
    let url = client.endpoint(&format!("v2/deals/{id}"));
    Ok(client.get_json(&url, &[]).await?)
}

pub(crate) async fn detail(args: DetailArgs) -> anyhow::Result<()> {
    let key = app_config::resolve_api_key(args.key.as_deref())?;
    let result = fetch_detail(&ApiClient::new(&key)?, args.id)
        .await
        .context("failed to get deal")?;
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;
    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[derive(Parser)]
    struct Search {
        #[command(flatten)]
        args: DealsArgs,
    }

    #[tokio::test]
    async fn public_labels_parties_and_pagination_go_to_v2() {
        let server = MockServer::start().await;
        let args = Search::parse_from([
            "deals",
            "--buyer",
            "買い手 A",
            "--seller",
            "売り手 B",
            "--target",
            "対象 C",
            "--scheme",
            "株式譲渡",
            "--sub-scheme",
            "TOB",
            "--sub-scheme",
            "MBO",
            "--industry-relationship",
            "同業種",
            "--deal-direction",
            "国内案件",
            "--min-acquisition-price-jpy",
            "1000000000",
            "--industry",
            "医薬品",
            "--party-role",
            "対象企業・事業",
            "--limit",
            "5",
            "--page",
            "2",
        ])
        .args;
        let row = json!({"id": 123, "scheme": "株式譲渡", "sub_schemes": ["TOB", "MBO"],
            "industry_relationship": "同業種", "buyer":{"name":"買い手 A"},
            "seller":{"name":"売り手 B"}, "target":{"name":"対象 C"}});
        Mock::given(method("GET"))
            .and(path("/research/api/v2/deals"))
            .and(header("Authorization", "Bearer test-key"))
            .and(query_param("page", "2"))
            .and(query_param("per_page", "5"))
            .and(query_param("buyer", "買い手 A"))
            .and(query_param("seller", "売り手 B"))
            .and(query_param("target", "対象 C"))
            .and(query_param("scheme[]", "株式譲渡"))
            .and(query_param("sub_schemes[]", "TOB"))
            .and(query_param("sub_schemes[]", "MBO"))
            .and(query_param("industry_relationship[]", "同業種"))
            .and(query_param("deal_direction[]", "国内案件"))
            .and(query_param("min_acquisition_price_jpy", "1000000000"))
            .and(query_param("industry[]", "医薬品"))
            .and(query_param("party_role", "対象企業・事業"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [row], "meta": {"next_page": 3}
            })))
            .expect(1)
            .mount(&server)
            .await;
        let client = ApiClient::for_test(&format!("{}/research/api/", server.uri()));
        assert_eq!(json!(args.search(&client).await.unwrap()), json!([row]));
    }

    #[test]
    fn sends_all_values_for_each_repeated_filter() {
        let args = Search::parse_from([
            "deals",
            "--scheme",
            "株式譲渡",
            "--scheme",
            "合併",
            "--industry-relationship",
            "同業種",
            "--industry-relationship",
            "異業種",
            "--deal-direction",
            "国内案件",
            "--deal-direction",
            "インバウンド",
            "--area",
            "東京都",
            "--area",
            "大阪府",
            "--industry",
            "医薬品",
            "--industry",
            "機械",
            "--disclosed-month",
            "1",
            "--disclosed-month",
            "12",
        ])
        .args;
        let query = args.query(1);
        for (name, expected) in [
            ("scheme[]", ["株式譲渡", "合併"]),
            ("industry_relationship[]", ["同業種", "異業種"]),
            ("deal_direction[]", ["国内案件", "インバウンド"]),
            ("area[]", ["東京都", "大阪府"]),
            ("industry[]", ["医薬品", "機械"]),
            ("disclosed_month[]", ["1", "12"]),
        ] {
            let actual: Vec<_> = query
                .iter()
                .filter(|(key, _)| key == &name)
                .map(|(_, value)| value.as_str())
                .collect();
            assert_eq!(actual, expected, "{name}");
        }
    }

    #[test]
    fn distinguishes_omitted_and_explicitly_empty_sub_schemes() {
        let omitted = Search::parse_from(["deals"]).args.query(1);
        assert!(!omitted.iter().any(|(key, _)| *key == "sub_schemes[]"));
        let explicit = Search::parse_from(["deals", "--no-sub-schemes"])
            .args
            .query(1);
        assert!(explicit.contains(&("sub_schemes[]", String::new())));
        assert!(
            Search::try_parse_from(["deals", "--no-sub-schemes", "--sub-scheme", "TOB"]).is_err()
        );
    }

    #[tokio::test]
    async fn fetches_detail_by_id_with_detail_only_fields() {
        let server = MockServer::start().await;
        let row = json!({"id": 7, "article": null, "source_url": null, "executed_on": null,
            "industry_relationship":"区分不明", "sub_schemes":[]});
        Mock::given(method("GET"))
            .and(path("/research/api/v2/deals/7"))
            .and(header("Authorization", "Bearer test-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&row))
            .expect(1)
            .mount(&server)
            .await;
        let client = ApiClient::for_test(&format!("{}/research/api/", server.uri()));
        assert_eq!(json!(fetch_detail(&client, 7).await.unwrap()), row);
    }
}
