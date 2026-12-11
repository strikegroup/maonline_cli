// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(super) struct RawResponse {
    pub(super) data: Vec<RawDeal>,
    pub(super) meta: RawMeta,
}

#[derive(Debug, Deserialize)]
pub(super) struct RawDealDetail {
    #[serde(flatten)]
    pub(super) deal: RawDeal,
    pub(super) article: Option<String>,
    pub(super) source_url: Option<String>,
    pub(super) executed_on: Option<String>,
    pub(super) planned_execution_on: Option<String>,
    pub(super) acquisition_price_status: Option<String>,
    pub(super) transaction_value_status: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RawDeal {
    pub(super) id: i64,
    pub(super) disclosed_on: Option<String>,
    pub(super) title: String,
    pub(super) scheme: Option<String>,
    pub(super) sub_schemes: Vec<String>,
    pub(super) industry_relationship: String,
    pub(super) deal_direction: Option<String>,
    pub(super) acquisition_price_jpy: Option<i64>,
    pub(super) transaction_value_jpy: Option<i64>,
    pub(super) buyer: RawParty,
    pub(super) target: RawParty,
    pub(super) seller: RawParty,
}

#[derive(Debug, Deserialize)]
pub(super) struct RawParty {
    pub(super) name: Option<String>,
    pub(super) securities_code: Option<String>,
    pub(super) corporate_number: Option<String>,
    pub(super) industry: Option<String>,
    pub(super) area: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(super) struct RawMeta {
    pub(super) current_page: u64,
    pub(super) next_page: Option<u64>,
    pub(super) prev_page: Option<u64>,
    pub(super) total_pages: u64,
    pub(super) total_count: u64,
}
