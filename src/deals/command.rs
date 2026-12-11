// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

use anyhow::Context;

#[derive(clap::Args, Debug)]
pub struct DealsArgs {
    #[command(flatten)]
    pagination: crate::pagination::Pagination,
    #[arg(
        long = "company",
        short = 'c',
        value_name = "COMPANY_NAME",
        help = "買い手・対象・売り手の企業名で曖昧検索します",
        value_parser = crate::input::non_empty
    )]
    company_name: Option<String>,
    #[arg(long, value_name = "YEN", value_parser = clap::value_parser!(i64).range(0..), help = "取得価額の下限を円単位で指定します")]
    min_acquisition_price_jpy: Option<i64>,
    #[arg(long, value_name = "YEN", value_parser = clap::value_parser!(i64).range(0..), help = "取得価額の上限を円単位で指定します")]
    max_acquisition_price_jpy: Option<i64>,
    #[arg(
        long,
        short,
        value_name = "SCHEME",
        help = "M&Aスキーム名で絞り込みます",
        value_parser = ["株式譲渡", "事業譲渡", "株式交換", "株式移転", "株式交付", "合併", "会社分割", "第三者割当増資", "未定", "その他"]
    )]
    scheme: Option<String>,
    #[arg(
        long,
        short,
        value_name = "CATEGORY",
        help = "国内外区分で絞り込みます（例: 国内案件、アウトバウンド）",
        value_parser = ["国内案件", "アウトバウンド", "インバウンド"]
    )]
    deal_direction: Option<String>,
    #[arg(
        long,
        short,
        value_name = "AREA",
        help = "対象エリア名で絞り込みます（例: 東京都）",
        value_parser = crate::input::non_empty
    )]
    area: Option<String>,
    #[arg(
        long,
        short,
        value_name = "API_KEY",
        help = "API キーを明示的に指定する場合"
    )]
    key: Option<String>,
}

pub async fn run(args: DealsArgs) -> anyhow::Result<()> {
    args.pagination.validate()?;
    if let (Some(min), Some(max)) = (
        args.min_acquisition_price_jpy,
        args.max_acquisition_price_jpy,
    ) {
        anyhow::ensure!(
            min <= max,
            "--min-acquisition-price-jpy must be less than or equal to --max-acquisition-price-jpy"
        );
    }
    let api_key = crate::app_config::resolve_api_key(args.key.as_deref())
        .context("failed to resolve M&A Online API key")?;

    let parameters = crate::deals::requester::RequestParameters {
        pagination: args.pagination,
        company_name: args.company_name,
        min_acquisition_price_jpy: args.min_acquisition_price_jpy,
        max_acquisition_price_jpy: args.max_acquisition_price_jpy,
        scheme: args.scheme,
        deal_direction: args.deal_direction,
        area: args.area,
    };

    let deals = crate::deals::requester::request_deals(&parameters, &api_key)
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
    use clap::Parser;

    use super::DealsArgs;

    #[derive(Debug, Parser)]
    struct TestCli {
        #[command(flatten)]
        args: DealsArgs,
    }

    #[test]
    fn defaults_to_one_page_and_accepts_the_api_price_ceiling() {
        let cli = TestCli::try_parse_from([
            "maonline",
            "--max-acquisition-price-jpy",
            "9223372036854775807",
        ])
        .unwrap();
        assert_eq!(cli.args.pagination.per_page, 50);
        assert_eq!(cli.args.pagination.page, 1);
        assert_eq!(cli.args.max_acquisition_price_jpy, Some(i64::MAX));
    }

    #[test]
    fn accepts_prices_over_u32_max() {
        let cli = TestCli::try_parse_from([
            "maonline",
            "--min-acquisition-price-jpy",
            "10000000000",
            "--max-acquisition-price-jpy",
            "20000000000",
        ])
        .expect("prices over u32::MAX must be accepted");

        assert_eq!(cli.args.min_acquisition_price_jpy, Some(10_000_000_000));
        assert_eq!(cli.args.max_acquisition_price_jpy, Some(20_000_000_000));
    }

    #[test]
    fn accepts_scheme_and_direction_labels() {
        let cli = TestCli::try_parse_from([
            "maonline",
            "--scheme",
            "株式譲渡",
            "--deal-direction",
            "アウトバウンド",
        ])
        .expect("scheme and string deal_direction must be accepted");

        assert_eq!(cli.args.scheme.as_deref(), Some("株式譲渡"));
        assert_eq!(cli.args.deal_direction.as_deref(), Some("アウトバウンド"));
    }
}
