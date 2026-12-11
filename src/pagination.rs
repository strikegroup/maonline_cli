// SPDX-FileCopyrightText: 2026 Strike Group Co., Ltd.
//
// SPDX-License-Identifier: Apache-2.0

#[derive(Debug, Clone, Copy, clap::Args)]
pub(crate) struct Pagination {
    #[arg(long, default_value_t = 50,
        value_parser = clap::value_parser!(u32).range(1..=200),
        help = "1ページの取得件数を指定します（1〜200、既定50）")]
    pub(crate) per_page: u32,
    #[arg(long, default_value_t = 1,
        value_parser = clap::value_parser!(u64).range(1..=i64::MAX as u64),
        help = "取得するページ番号を指定します（既定1）")]
    pub(crate) page: u64,
}

impl Default for Pagination {
    fn default() -> Self {
        Self {
            per_page: 50,
            page: 1,
        }
    }
}

impl Pagination {
    pub(crate) fn validate(&self) -> anyhow::Result<()> {
        anyhow::ensure!(
            self.page
                .saturating_sub(1)
                .checked_mul(u64::from(self.per_page))
                .is_some_and(|offset| offset <= i64::MAX as u64),
            "--page is too large for --per-page"
        );
        Ok(())
    }
}
