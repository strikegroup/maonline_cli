// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use serde::Serialize;

use super::raw_response::{RawDeal, RawDealDetail, RawMeta, RawParty, RawResponse};

#[derive(Debug, Serialize)]
pub(super) struct DealList {
    pub(super) data: Vec<Deal>,
    pub(super) meta: PaginationMeta,
}

#[derive(Debug, Serialize)]
pub(super) struct DealDetail {
    #[serde(flatten)]
    deal: Deal,
    article: Option<String>,
    source_url: Option<String>,
    executed_on: Option<String>,
    planned_execution_on: Option<String>,
    acquisition_price_status: Option<String>,
    transaction_value_status: Option<String>,
}

#[derive(Debug, Serialize)]
pub(super) struct Deal {
    pub(super) id: i64,
    pub(super) disclosed_on: Option<String>,
    pub(super) title: String,
    pub(super) scheme: Option<String>,
    pub(super) sub_schemes: Vec<String>,
    pub(super) industry_relationship: String,
    pub(super) deal_direction: Option<String>,
    pub(super) acquisition_price_jpy: Option<i64>,
    pub(super) transaction_value_jpy: Option<i64>,
    pub(super) buyer: Party,
    pub(super) target: Party,
    pub(super) seller: Party,
}

#[derive(Debug, Serialize)]
pub(super) struct Party {
    pub(super) name: Option<String>,
    pub(super) securities_code: Option<String>,
    pub(super) corporate_number: Option<String>,
    pub(super) industry: Option<String>,
    pub(super) area: Option<String>,
}

#[derive(Debug, Serialize)]
pub(super) struct PaginationMeta {
    pub(super) current_page: u64,
    pub(super) next_page: Option<u64>,
    pub(super) prev_page: Option<u64>,
    pub(super) total_pages: u64,
    pub(super) total_count: u64,
}

// APIの変更を内部・出力モデルへ波及させないため、同名の項目も明示的に変換する。
impl From<RawResponse> for DealList {
    fn from(raw: RawResponse) -> Self {
        Self {
            data: raw.data.into_iter().map(Deal::from).collect(),
            meta: PaginationMeta::from(raw.meta),
        }
    }
}

impl From<RawDeal> for Deal {
    fn from(raw: RawDeal) -> Self {
        Self {
            id: raw.id,
            disclosed_on: raw.disclosed_on,
            title: raw.title,
            scheme: raw.scheme,
            sub_schemes: raw.sub_schemes,
            industry_relationship: raw.industry_relationship,
            deal_direction: raw.deal_direction,
            acquisition_price_jpy: raw.acquisition_price_jpy,
            transaction_value_jpy: raw.transaction_value_jpy,
            buyer: Party::from(raw.buyer),
            target: Party::from(raw.target),
            seller: Party::from(raw.seller),
        }
    }
}

impl From<RawDealDetail> for DealDetail {
    fn from(raw: RawDealDetail) -> Self {
        Self {
            deal: Deal::from(raw.deal),
            article: raw.article,
            source_url: raw.source_url,
            executed_on: raw.executed_on,
            planned_execution_on: raw.planned_execution_on,
            acquisition_price_status: raw.acquisition_price_status,
            transaction_value_status: raw.transaction_value_status,
        }
    }
}

impl From<RawParty> for Party {
    fn from(raw: RawParty) -> Self {
        Self {
            name: raw.name,
            securities_code: raw.securities_code,
            corporate_number: raw.corporate_number,
            industry: raw.industry,
            area: raw.area,
        }
    }
}

impl From<RawMeta> for PaginationMeta {
    fn from(raw: RawMeta) -> Self {
        Self {
            current_page: raw.current_page,
            next_page: raw.next_page,
            prev_page: raw.prev_page,
            total_pages: raw.total_pages,
            total_count: raw.total_count,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    #[test]
    fn converts_api_fields_and_metadata_without_publishing_unknown_fields() {
        let expected: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/deals.json")).unwrap();
        let mut input = expected.clone();
        input["internal"] = json!("private");
        input["data"][0]["internal_code"] = json!("4");
        input["data"][0]["buyer"]["internal_id"] = json!(123);
        input["meta"]["internal"] = json!(true);
        let raw: RawResponse = serde_json::from_value(input).unwrap();
        let output = serde_json::to_value(DealList::from(raw)).unwrap();
        assert_eq!(output, expected);
    }

    #[test]
    fn preserves_nulls_empty_classifications_and_future_labels() {
        let mut input: Value =
            serde_json::from_str(include_str!("../../tests/fixtures/deals.json")).unwrap();
        input["data"][0]["disclosed_on"] = Value::Null;
        input["data"][0]["scheme"] = Value::Null;
        input["data"][0]["deal_direction"] = Value::Null;
        input["data"][0]["sub_schemes"] = json!([]);
        input["data"][0]["acquisition_price_jpy"] = Value::Null;
        input["data"][0]["industry_relationship"] = json!("将来の分類");
        let raw: RawResponse = serde_json::from_value(input.clone()).unwrap();
        assert_eq!(serde_json::to_value(DealList::from(raw)).unwrap(), input);
    }
}
