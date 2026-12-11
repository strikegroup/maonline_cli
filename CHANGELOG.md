# Changelog

## [0.1.0] - Unreleased

### Breaking changes

- 案件一覧を `/deals` と新しいJSON項目へ移行し、CLIを `deals` に統一。
- 出力を `data`・`meta` を持つJSONオブジェクトへ変更。
- 既定50件の1ページ取得とし、`--limit` を `--per-page` に変更。
- 取得価額の引数名を `--min-acquisition-price-jpy`・`--max-acquisition-price-jpy` に変更。
- 国内外区分を `--deal-direction` に変更し、スキーム・国内外区分に日本語ラベルを採用。

### Added

- `deal <id>` による案件詳細の取得。
- 当事者別名称、キーワード、公表日・月、取引総額、業種・役割、TOB/MBOによる案件検索。
- 分類・所在地・業種・公表月の複数値指定と、追加分類の記録がない案件の検索。

### Changed

- API受信型と内部・出力型の分離を維持し、当事者・ページ情報を含めて明示的に変換。
- 検索条件の型と検証をCLI・HTTPから分離。
- 欠損値、法人番号、英数字の証券コード、追加分類の配列に対応。

## [0.0.5](https://github.com/strikegroup/maonline_cli/compare/v0.0.4...v0.0.5) - 2026-11-24

### Added

- companiesとnewsを削除してM&A案件検索に集約

### Other

- 旧機能の痕跡と変更経緯の表現を整理

## [0.0.4](https://github.com/strikegroup/maonline_cli/compare/v0.0.3...v0.0.4) - 2026-11-06

### Added

- 検索結果の件数とページ指定を追加
- 検索条件の入力検証と正規化を追加

### Other

- edinet_cliに合わせたmise開発環境設定を追加

## [0.0.3](https://github.com/strikegroup/maonline_cli/compare/v0.0.2...v0.0.3) - 2026-10-23

### Added

- 標準エラーへの診断ログと詳細度オプションを追加
- 環境変数によるAPIキー指定を追加
- API通信の共通化とタイムアウト・再試行を追加

### Fixed

- Homebrewとnpmの公開処理を再実行可能に変更

### Other

- 模擬APIによる通信とページ取得の検証を追加

## [0.0.2](https://github.com/strikegroup/maonline_cli/compare/v0.0.1...v0.0.2) - 2026-10-20

### Other

- README 更新

## [0.0.1]

### Added

- npm と APT の配布構成を追加。

### Changed

- crates.io の自動公開を有効化。
