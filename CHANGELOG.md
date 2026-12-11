# Changelog

## [0.1.0](https://github.com/strikegroup/maonline_cli/compare/v0.0.6...v0.1.0) - 2026-12-11

### Added

- 案件IDから詳細を取得するコマンドを追加
- 案件検索の追加条件と複数値指定に対応
- [**breaking**] 案件一覧をdeals APIと新しい出力仕様へ移行

### Other

- READMEの検索から詳細取得までの流れを整理
- 変更履歴の更新をリリース自動化に戻す
- 案件詳細の利用例と開発手順を追加
- 追加検索条件の利用例と設計方針を更新
- 案件検索条件をCLIとHTTPから分離
- READMEの編集方針をAGENTS.mdに追加
- READMEの注釈と出力例を初回利用向けに整理
- READMEをユースケース中心の構成に戻す

## [0.0.6](https://github.com/strikegroup/maonline_cli/compare/v0.0.5...v0.0.6) - 2026-11-24

### Fixed

- Apple Silicon向けリリースランナーをmacos-15に変更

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
