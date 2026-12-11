// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use crate::api_client::ApiClient;

use super::{data::DealList, raw_response::RawResponse};

use super::search::{SearchCriteria, SearchFilters};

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

fn query_parameters(
    parameters: &SearchFilters,
    pagination: crate::pagination::Pagination,
) -> Vec<(&'static str, String)> {
    let mut query = vec![
        ("page", pagination.page.to_string()),
        ("per_page", pagination.per_page.to_string()),
    ];
    if let Some(value) = &parameters.company_name {
        query.push(("company_name", value.clone()));
    }
    if let Some(value) = parameters.min_acquisition_price_jpy {
        query.push(("min_acquisition_price_jpy", value.to_string()));
    }
    if let Some(value) = parameters.max_acquisition_price_jpy {
        query.push(("max_acquisition_price_jpy", value.to_string()));
    }
    if let Some(value) = &parameters.scheme {
        query.push(("scheme", value.label().to_owned()));
    }
    if let Some(value) = &parameters.deal_direction {
        query.push(("deal_direction", value.label().to_owned()));
    }
    if let Some(value) = &parameters.area {
        query.push(("area", value.clone()));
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
            .and(query_param("scheme", "株式譲渡"))
            .and(query_param("deal_direction", "国内案件"))
            .and(query_param("area", "東京都"))
            .respond_with(ResponseTemplate::new(200).set_body_json(&fixture))
            .expect(1)
            .mount(&server)
            .await;
        let client = ApiClient::for_test(&format!("{}/research/api/v1/", server.uri()));
        let criteria = SearchCriteria::new(SearchFilters {
            company_name: Some("サンプル 株式会社".into()),
            min_acquisition_price_jpy: Some(10_000_000_000),
            max_acquisition_price_jpy: Some(i64::MAX),
            scheme: Some(super::super::search::Scheme::StockTransfer),
            deal_direction: Some(super::super::search::DealDirection::Domestic),
            area: Some("東京都".into()),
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
}
