// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use crate::api_client::ApiClient;

use super::{
    data::{DealDetail, DealList},
    raw_response::{RawDealDetail, RawResponse},
};

use super::search::{SearchCriteria, SearchFilters, SubSchemeFilter};

pub(super) async fn request_deals(
    criteria: &SearchCriteria,
    pagination: crate::pagination::Pagination,
    api_key: &str,
) -> anyhow::Result<DealList> {
    let client = ApiClient::new(api_key)?;
    request_with_client(criteria, pagination, &client).await
}

async fn request_with_client(
    criteria: &SearchCriteria,
    pagination: crate::pagination::Pagination,
    client: &ApiClient,
) -> anyhow::Result<DealList> {
    tracing::debug!(page = pagination.page, "fetching API page");
    let response = client
        .get_json::<RawResponse>(
            &client.endpoint("deals"),
            &query_parameters(criteria.filters(), pagination),
        )
        .await?;
    Ok(DealList::from(response))
}

pub(super) async fn request_deal(id: i64, api_key: &str) -> anyhow::Result<DealDetail> {
    let client = ApiClient::new(api_key)?;
    Ok(request_detail_with_client(id, &client).await?)
}

async fn request_detail_with_client(
    id: i64,
    client: &ApiClient,
) -> Result<DealDetail, crate::api_client::ApiError> {
    let url = client.endpoint(&format!("deals/{id}"));
    let response = client.get_json::<RawDealDetail>(&url, &[]).await?;
    Ok(DealDetail::from(response))
}

fn query_parameters(
    parameters: &SearchFilters,
    pagination: crate::pagination::Pagination,
) -> Vec<(&'static str, String)> {
    let mut query = vec![
        ("page", pagination.page.to_string()),
        ("per_page", pagination.per_page.to_string()),
    ];
    if let Some(value) = &parameters.company_name {
        query.push(("company_name", value.to_string()));
    }
    if let Some(value) = &parameters.buyer {
        query.push(("buyer", value.to_string()));
    }
    if let Some(value) = &parameters.target {
        query.push(("target", value.to_string()));
    }
    if let Some(value) = &parameters.seller {
        query.push(("seller", value.to_string()));
    }
    if let Some(value) = &parameters.keyword {
        query.push(("keyword", value.to_string()));
    }
    if let Some(value) = &parameters.disclosed_from {
        query.push(("disclosed_from", value.to_string()));
    }
    if let Some(value) = &parameters.disclosed_to {
        query.push(("disclosed_to", value.to_string()));
    }
    if let Some(value) = &parameters.min_acquisition_price_jpy {
        query.push(("min_acquisition_price_jpy", value.to_string()));
    }
    if let Some(value) = &parameters.max_acquisition_price_jpy {
        query.push(("max_acquisition_price_jpy", value.to_string()));
    }
    if let Some(value) = &parameters.min_transaction_value_jpy {
        query.push(("min_transaction_value_jpy", value.to_string()));
    }
    if let Some(value) = &parameters.max_transaction_value_jpy {
        query.push(("max_transaction_value_jpy", value.to_string()));
    }
    for value in &parameters.schemes {
        query.push(("scheme[]", value.label().to_owned()));
    }
    for value in &parameters.industry_relationships {
        query.push(("industry_relationship[]", value.label().to_owned()));
    }
    for value in &parameters.deal_directions {
        query.push(("deal_direction[]", value.label().to_owned()));
    }
    for value in &parameters.disclosed_months {
        query.push(("disclosed_month[]", value.to_string()));
    }
    for value in &parameters.areas {
        query.push(("area[]", value.clone()));
    }
    for value in &parameters.industries {
        query.push(("industry[]", value.clone()));
    }
    if let Some(value) = parameters.party_role {
        query.push(("party_role", value.label().to_owned()));
    }
    match &parameters.sub_schemes {
        SubSchemeFilter::Any => {}
        SubSchemeFilter::AllOf(values) => {
            for value in values {
                query.push(("sub_schemes[]", value.label().to_owned()));
            }
        }
        SubSchemeFilter::Unclassified => query.push(("sub_schemes[]", String::new())),
    }

    query
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[tokio::test]
    async fn fetches_detail_by_id_from_search_results() {
        let server = MockServer::start().await;
        let list: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/deals.json")).unwrap();
        let mut detail = list["data"][0].clone();
        detail["article"] = json!("案件の本文");
        detail["source_url"] = json!("https://example.org/disclosure");
        detail["executed_on"] = Value::Null;
        detail["planned_execution_on"] = json!("2026-12-31");
        detail["acquisition_price_status"] = json!("通常");
        detail["transaction_value_status"] = Value::Null;

        let mut api_detail = detail.clone();
        api_detail["internal"] = json!("internal value");
        Mock::given(method("GET"))
            .and(path("/research/api/v1/deals"))
            .and(header("authorization", "Bearer test-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(list))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/research/api/v1/deals/12345"))
            .and(header("authorization", "Bearer test-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(api_detail))
            .expect(1)
            .mount(&server)
            .await;
        let client = ApiClient::for_test(&format!("{}/research/api/v1/", server.uri()));
        let criteria = SearchCriteria::new(SearchFilters::default()).unwrap();

        let result = request_with_client(&criteria, Default::default(), &client)
            .await
            .unwrap();
        let output = serde_json::to_value(result).unwrap();
        let id = output["data"][0]["id"].as_i64().unwrap();
        let result = request_detail_with_client(id, &client).await.unwrap();

        assert_eq!(serde_json::to_value(result).unwrap(), detail);
        assert!(
            server.received_requests().await.unwrap()[1]
                .url
                .query()
                .is_none()
        );
    }

    #[tokio::test]
    async fn reports_unknown_deal_without_retrying() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/deals/12345"))
            .respond_with(ResponseTemplate::new(404).set_body_json(json!({"error": "not_found"})))
            .expect(1)
            .mount(&server)
            .await;
        let client = ApiClient::for_test(&format!("{}/", server.uri()));
        let error = request_detail_with_client(12345, &client)
            .await
            .unwrap_err();
        assert_eq!(error.kind, crate::api_client::ErrorKind::NotFound);
        assert_eq!(error.status, Some(reqwest::StatusCode::NOT_FOUND));
    }

    #[tokio::test]
    async fn sends_new_filters_and_preserves_the_selected_page_envelope() {
        let server = MockServer::start().await;
        let fixture: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/deals.json")).unwrap();
        Mock::given(method("GET"))
            .and(path("/research/api/v1/deals"))
            .and(header("authorization", "Bearer test-key"))
            .and(query_param("page", "2"))
            .and(query_param("per_page", "50"))
            .and(query_param("company_name", "サンプル 株式会社"))
            .and(query_param("min_acquisition_price_jpy", "10000000000"))
            .and(query_param(
                "max_acquisition_price_jpy",
                "9223372036854775807",
            ))
            .and(query_param("scheme[]", "株式譲渡"))
            .and(query_param("deal_direction[]", "国内案件"))
            .and(query_param("area[]", "東京都"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&fixture))
            .expect(1)
            .mount(&server)
            .await;
        let client = ApiClient::for_test(&format!("{}/research/api/v1/", server.uri()));
        let criteria = SearchCriteria::new(SearchFilters {
            company_name: Some("サンプル 株式会社".into()),
            min_acquisition_price_jpy: Some(10_000_000_000),
            max_acquisition_price_jpy: Some(i64::MAX),
            schemes: vec![super::super::search::Scheme::StockTransfer],
            deal_directions: vec![super::super::search::DealDirection::Domestic],
            areas: vec!["東京都".into()],
            ..Default::default()
        })
        .unwrap();
        let result = request_with_client(
            &criteria,
            crate::pagination::Pagination {
                page: 2,
                ..Default::default()
            },
            &client,
        )
        .await
        .unwrap();
        assert_eq!(serde_json::to_value(result).unwrap(), fixture);
        let requests = server.received_requests().await.unwrap();
        assert_eq!(
            requests.len(),
            1,
            "next_page must not trigger another request"
        );
        assert_eq!(requests[0].url.query_pairs().count(), 8);
    }

    #[tokio::test]
    async fn defaults_to_fifty_items_and_preserves_an_empty_page() {
        let server = MockServer::start().await;
        let fixture = json!({"data": [], "meta": {
            "current_page": 1, "next_page": null, "prev_page": null,
            "total_pages": 0, "total_count": 0
        }});
        Mock::given(path("/deals"))
            .and(query_param("page", "1"))
            .and(query_param("per_page", "50"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&fixture))
            .expect(1)
            .mount(&server)
            .await;
        let client = ApiClient::for_test(&format!("{}/", server.uri()));
        let result = request_with_client(
            &SearchCriteria::new(SearchFilters::default()).unwrap(),
            Default::default(),
            &client,
        )
        .await
        .unwrap();
        assert_eq!(serde_json::to_value(result).unwrap(), fixture);
    }

    #[tokio::test]
    async fn rejects_legacy_response_and_invalid_filters_without_disclosing_body() {
        for (status, body) in [
            (200, json!({"data": [], "meta": {"next_page": null}})),
            (422, json!({"error": "private search terms"})),
        ] {
            let server = MockServer::start().await;
            Mock::given(path("/deals"))
                .respond_with(ResponseTemplate::new(status).set_body_json(body))
                .expect(1)
                .mount(&server)
                .await;
            let client = ApiClient::for_test(&format!("{}/", server.uri()));
            let error = request_with_client(
                &SearchCriteria::new(SearchFilters::default()).unwrap(),
                Default::default(),
                &client,
            )
            .await
            .unwrap_err();
            assert!(!format!("{error:#?}").contains("private search terms"));
            assert!(error.to_string().contains(&status.to_string()));
        }
    }
    #[tokio::test]
    async fn encodes_all_search_filters_and_repeated_values_without_losing_conditions() {
        use super::super::search::{
            DealDirection, IndustryRelationship, PartyRole, Scheme, SubScheme,
        };
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/deals"))
            .and(header("authorization", "Bearer test-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [], "meta": {"current_page": 1, "next_page": null,
                    "prev_page": null, "total_pages": 0, "total_count": 0}
            })))
            .expect(1)
            .mount(&server)
            .await;
        let criteria = SearchCriteria::new(SearchFilters {
            company_name: Some(" サンプル 株式会社 ".into()),
            buyer: Some(" 買い手 & A ".into()),
            target: Some("対象/事業".into()),
            seller: Some("売り手+法人".into()),
            keyword: Some("子会社化 #1".into()),
            disclosed_from: Some("2024-02-29".parse().unwrap()),
            disclosed_to: Some("2026-12-31".parse().unwrap()),
            disclosed_months: vec![2, 12],
            min_acquisition_price_jpy: Some(0),
            max_acquisition_price_jpy: Some(i64::MAX),
            min_transaction_value_jpy: Some(10_000_000_000),
            max_transaction_value_jpy: Some(i64::MAX),
            schemes: vec![Scheme::Merger, Scheme::BusinessTransfer],
            sub_schemes: SubSchemeFilter::AllOf(vec![SubScheme::Tob, SubScheme::Mbo]),
            industry_relationships: vec![IndustryRelationship::Same, IndustryRelationship::Unknown],
            deal_directions: vec![DealDirection::Outbound, DealDirection::Inbound],
            areas: vec!["東京都".into(), "大阪府".into()],
            industries: vec!["機械".into(), "鉱業".into()],
            party_role: Some(PartyRole::Target),
        })
        .unwrap();
        let client = ApiClient::for_test(&format!("{}/", server.uri()));
        request_with_client(&criteria, Default::default(), &client)
            .await
            .unwrap();
        let requests = server.received_requests().await.unwrap();
        let mut actual = requests[0]
            .url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect::<Vec<_>>();
        let mut expected = [
            ("page", "1"),
            ("per_page", "50"),
            ("company_name", "サンプル 株式会社"),
            ("buyer", "買い手 & A"),
            ("target", "対象/事業"),
            ("seller", "売り手+法人"),
            ("keyword", "子会社化 #1"),
            ("disclosed_from", "2024-02-29"),
            ("disclosed_to", "2026-12-31"),
            ("disclosed_month[]", "2"),
            ("disclosed_month[]", "12"),
            ("min_acquisition_price_jpy", "0"),
            ("max_acquisition_price_jpy", "9223372036854775807"),
            ("min_transaction_value_jpy", "10000000000"),
            ("max_transaction_value_jpy", "9223372036854775807"),
            ("scheme[]", "合併"),
            ("scheme[]", "事業譲渡"),
            ("sub_schemes[]", "TOB"),
            ("sub_schemes[]", "MBO"),
            ("industry_relationship[]", "同業種"),
            ("industry_relationship[]", "区分不明"),
            ("deal_direction[]", "アウトバウンド"),
            ("deal_direction[]", "インバウンド"),
            ("area[]", "東京都"),
            ("area[]", "大阪府"),
            ("industry[]", "機械"),
            ("industry[]", "鉱業"),
            ("party_role", "対象企業・事業"),
        ]
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .to_vec();
        actual.sort();
        expected.sort();
        assert_eq!(actual, expected);
    }

    #[tokio::test]
    async fn sends_an_explicit_empty_array_only_for_unclassified_sub_schemes() {
        let server = MockServer::start().await;
        Mock::given(path("/deals"))
            .and(query_param("sub_schemes[]", ""))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "data": [], "meta": {"current_page": 1, "next_page": null,
                    "prev_page": null, "total_pages": 0, "total_count": 0}
            })))
            .expect(1)
            .mount(&server)
            .await;
        let criteria = SearchCriteria::new(SearchFilters {
            sub_schemes: SubSchemeFilter::Unclassified,
            ..Default::default()
        })
        .unwrap();
        let client = ApiClient::for_test(&format!("{}/", server.uri()));
        request_with_client(&criteria, Default::default(), &client)
            .await
            .unwrap();
        assert_eq!(
            server.received_requests().await.unwrap()[0]
                .url
                .query_pairs()
                .count(),
            3
        );
        let unspecified = SearchCriteria::new(SearchFilters::default()).unwrap();
        assert_eq!(
            query_parameters(unspecified.filters(), Default::default()).len(),
            2
        );
    }
}
