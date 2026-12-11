# Development Guide

このドキュメントは、M&A Online CLI を開発・保守する人向けのガイドです。利用方法は [README](../README.md) を参照してください。

## 開発環境の準備

### 1. 前提ツールを用意する

- Rust（stable toolchain）
- Cargo

リリース設定を変更する場合は、`cargo-dist` 0.32.0 も必要です。

### 2. リポジトリを取得する

```bash
git clone https://github.com/strikegroup/maonline_cli
cd maonline_cli
```

### 3. API キーを登録する

M&A Online API を使う動作確認には API キーが必要です。`setup` で登録すると、OS 標準の設定ディレクトリにある `config.toml` へ保存されます。

```bash
cargo run -- setup --key <YOUR_MAONLINE_API_KEY>
cargo run -- status
```

検索時の API キーは `--key` → 環境変数 `MAONLINE_API_KEY` → `config.toml` の順で解決します。空の環境変数は無視します。作業ディレクトリの `.env` も読み込みます。必要なら `.env.example` をコピーして設定してください（`.env` はGit管理対象外です）。`setup` は明示的なキー指定と利用特約への同意を必要とします。

### 4. 基本チェックを実行する

```bash
cargo fmt --check
cargo check --locked
cargo test --locked
cargo run -- --help
cargo run -- deals --help
cargo run -- deal --help
cargo run -- setup --help
cargo run -- status --help
```

公開処理のテストにはNode.js 24も使用します。

```bash
node --test .github/scripts/publish.test.mjs
```

API契約の架空のレスポンスは `tests/fixtures/deals.json` で管理します。通常のテストは外部 API に接続しません。登録済み API キーを使う疎通確認は個別に実行します。

```bash
cargo run -- deals --company ストライク --per-page 1
# 12345 を検索結果の id に置き換える
cargo run -- deal 12345
```

## プロジェクト構成

このリポジトリは単一 crate 構成です。CLI と M&A 案件 API のクライアントを同じ crate 内で管理します。

```text
.
├── .github/workflows/
├── docs/
│   └── development.md
├── src/
│   ├── api_client.rs
│   ├── app_config.rs
│   ├── app_paths.rs
│   ├── main.rs
│   └── deals/
├── Cargo.toml
├── release-plz.toml
└── README.md
```

主な責務は次の通りです。

- `src/main.rs`: CLI のサブコマンド、ヘルプ、実行フローを定義します。
- `src/api_client.rs`: 共通HTTPクライアント、タイムアウト、再試行を担当します。
- `src/app_config.rs`: API キーの保存、読込、解決を担当します。
- `src/app_paths.rs`: OS 標準の設定・データ保存先を解決します。
- `src/deals/`: M&A 案件の検索・詳細取得と出力モデルへの変換を担当します。

## API クライアントの構成

モジュール依存と主要な型の関係は [C3 / C4 構成図](c4-model.html) で確認できます。

`src/deals/` は次の責務に分かれています。

- `command.rs`: clapによるCLI引数の解析、検索条件への変換、認証情報の解決、検索と詳細取得の出力。
- `search.rs`: CLI・HTTPに依存しない検索条件の型、文字列の正規化、範囲と組み合わせの検証。
- `requester.rs`: 検証済み検索条件からAPIクエリへの変換、一覧と詳細の取得。
- `raw_response.rs`: API受信専用型。
- `data.rs`: 内部・出力型と受信型からの明示的変換。

`SearchFilters` を `SearchCriteria::new` に渡して検証し、以後は読み取り専用で通信層へ渡します。新しい条件を追加するときは、検索モデル、CLIへの接続、APIクエリ変換をそれぞれ更新してください。公開パラメータ名や配列のエンコードは `requester.rs` に置きます。

HTTP 通信は `api_client.rs` に集約しています。接続タイムアウトは5秒、1リクエストは30秒です。通信失敗と HTTP 429・500・502・503・504 は最大3回再試行します。待機は指数バックオフと `Retry-After`（秒数またはHTTP日時）に対応し、1回あたり最大30秒です。認証失敗や不正なJSONは再試行せず、エラーを分類して返します。

API キーは Bearer 認証として送信します。案件一覧は `/research/api/v1/deals` から指定した1ページだけを取得します。`--per-page` は1〜200（既定50）、`--page` は1以上（既定1）です。ページのオフセットはサーバーの符号付き64ビット上限を超えないことを検証します。後続ページへ自動では進みません。

`raw_response.rs` の受信専用型（`Deserialize`）と `data.rs` の内部・出力型（`Serialize`）を分離しています。案件、当事者、ページ情報を `From` で明示的に変換し、APIとの結合をこの境界に閉じ込めます。項目が同じでも変換を省略しないでください。受信した未知の項目は出力へ自動追加しません。分類の出力は文字列として将来のラベルを保持します。

一覧の出力は `data` と `meta` を持つ整形済みJSONです。`meta` は `current_page`、`next_page`、`prev_page`、`total_pages`、`total_count` を保持します。案件の欠損値は `null`、追加分類なしは空配列、証券コードと法人番号は文字列です。エラーは `anyhow` のコンテキストを付けて返します。

案件詳細は `/research/api/v1/deals/{id}` から取得します。`deal` は正の64ビット整数を案件IDとして受け取り、認証情報の解決前に検証します。`RawDealDetail` と `DealDetail` はそれぞれ一覧の案件型を内包し、JSONでは共通項目と詳細項目を同じ階層に出力します。詳細は案件1件のJSONオブジェクトです。

API 項目やクエリパラメータを変更する場合は、次を合わせて確認してください。

- CLI 引数と API パラメータの対応
- URL エンコード
- ページネーション
- `raw_response` から出力モデルへの変換
- 欠損可能なフィールドの型
- README のコマンドリファレンスとレスポンス例

## 検索条件の仕様

分類・役割は専用の列挙型で受け取り、名称・キーワード・所在地・業種は前後の空白だけを取り除きます。日付は `chrono` の日付型を使い、厳密な `YYYY-MM-DD` 形式と実在性を検証します。型の解析エラーに入力値を埋め込まないでください。

- 名称条件は `company_name`・`buyer`・`target`・`seller`、キーワードは `keyword` として送ります。
- 日付範囲は両端を含みます。開始日が終了日以下であることを確認します。
- 取得価額と取引総額はそれぞれ0〜`i64::MAX` の範囲で、下限が上限以下であることを確認します。
- スキーム・国内外区分・業種の関係・所在地・業種・公表月の複数値はORです。`scheme[]` などの配列パラメータとして送り、異なる条件同士はANDになります。
- 追加分類は `SubSchemeFilter` で条件なし・指定分類をすべて含む・分類の記録なしを区別します。条件なしはパラメータを省略し、指定時は `sub_schemes[]=TOB` など、分類なしは `sub_schemes[]=` を送ります。
- `--sub-scheme` と `--no-sub-schemes` は同時に指定できません。
- `party_role` は所在地または業種を必要とします。両方を指定した場合は同じ当事者の所在地・業種に照合します。
- 空のリストは通常「条件なし」を意味します。ただし `SubSchemeFilter::AllOf` の空リストは不正です。

| 分類 | 入力値 |
|---|---|
| スキーム | 株式譲渡、事業譲渡、株式交換、株式移転、株式交付、合併、会社分割、第三者割当増資、未定、その他 |
| 国内外区分 | 国内案件、アウトバウンド、インバウンド |
| 業種の関係 | 同業種、異業種、区分不明 |
| 当事者役割 | 買い手、対象企業・事業、売り手 |
| 追加分類 | TOB、MBO |

検索入力の分類は許可値を型で制限します。出力の分類は文字列で保持し、サーバーの新しい分類を失わないようにします。入力側の分類追加と、出力モデルの変更は独立して判断してください。

## 診断ログ

`tracing` でアプリケーションの診断を標準エラーへ出力します。既定はinfo、`-v` はdebug、`-vv` はtrace、`-q` はwarn、`-qq` はerror、`-qqq` は非表示です。フラグはサブコマンドの前後で使用できます。

コマンド名、試行回数、HTTPステータス、ページ番号、再試行待機時間を記録します。キー、検索条件、URL、レスポンス本文、引数全体は記録しません。依存ライブラリのログと `RUST_LOG` は有効にしません。エラーへ元のHTTPエラーやTOML解析エラーを付けると機密情報が混入するため、分類済みのエラーに変換してください。

## テスト方針

単体テストでは、主に次を確認します。

- CLI ヘルプと引数の解析、繰り返し指定、追加分類の3状態
- 新しいAPIクエリの組み立てとURLエンコード
- API レスポンスのデシリアライズ
- 外部出力モデルへの変換
- ローカル模擬HTTPサーバー（wiremock）での認証ヘッダー、指定した1ページの取得、429・5xxの再試行、401・不正JSON・タイムアウト
- CLI・HTTPを使わない検索モデルの検証（日付の実在性と範囲、金額範囲、役割の依存条件、空白入力と前後空白の除去）
- 模擬HTTPサーバーでの全条件の送信、日本語・記号のURLエンコード、複数値の保持、分類なしの空配列表現
- 件数・ページ指定、後続ページを取得しないこと、空ページとページメタデータの保持
- 一覧のIDによる詳細取得、詳細項目の欠損値・404・不正IDの扱い

外部 API の可用性や実データに依存する確認は自動テストへ含めず、登録済み API キーを使って手動で確認します。API キーそのものをテストコード、ログ、コミットへ含めないでください。

## リリース

CI は push と pull request に対して、フォーマット、ビルド、テストを実行します。

リリースは release-plz が作成する Release PR のマージを契機に行います。`release_always = false` により、通常の変更を `main` に push しただけでは公開しません。手動のタグ作成や先行した `cargo publish` は避けてください。

初回は未公開 crate の更新差分がないため、配布設定のマージと認証設定を済ませた後、`Release-plz` ワークフローを `main` に対して手動実行し、`initial_release` を `true` にします。この操作で初回の crates.io 公開とバイナリ配布が開始されます。以降の公開は Release PR を使用します。

`release-plz` がリリースPR、タグ、GitHub Releaseを管理し、リリース作成後に cargo-dist のワークフローを起動します。cargo-dist は各対象プラットフォームの配布物を作成し、GitHub Release の公開、Homebrew Formula の更新、npm パッケージの公開を行います。リリース公開後に、APT ワークフローが署名付きリポジトリを GitHub Pages へ公開します。

`Cargo.toml` の `[workspace.metadata.dist]` を変更した場合は、ワークフローを再生成して差分を確認します。

```bash
dist generate
dist generate --check
dist plan
```

`.github/workflows/release.yml` と `strikegroup/homebrew-tap` の Formula は生成物です。通常は手作業で編集しません。

Homebrew と npm の公開は、それぞれ `publish-homebrew.yml`、`publish-npm.yml` から `.github/scripts/publish.mjs` を実行します。Homebrew は整形後のFormulaに差分がなければコミット・pushを省略します。npm は `npm pack --dry-run` で得た配布内容のintegrityをレジストリと比較し、同一の公開済みバージョンなら省略します。同一バージョンのチェックサムが異なる場合（Homebrew・npm）、またはnpmの認証・通信確認に失敗した場合は停止します。これにより、公開処理の一部が失敗した場合も同じリリースを再実行できます。

Homebrewを独自の公開ジョブに置き換えているため、`dist generate` は組み込みHomebrew公開ジョブが無効という警告を出します。`tap` はFormulaの生成に必要な設定として残しています。生成されたワークフローの `custom-publish-homebrew` が呼び出されることを確認してください。

リリースには、GitHub Actions の次のSecretを使用します。

- `HOMEBREW_TAP_TOKEN`: Homebrew Tap の更新
- `CARGO_REGISTRY_TOKEN`: crates.io 公開の認証
- `APT_GPG_PRIVATE_KEY`: APT リポジトリの署名用秘密鍵
- `APT_GPG_PASSPHRASE`: APT 署名鍵のパスフレーズ

`release-plz.toml` では crates.io 公開を有効にしています。公開には `CARGO_REGISTRY_TOKEN` の登録が必要です。

npm は初回リリースのバイナリ公開後にパッケージを手動公開し、Trusted Publisher に `strikegroup/maonline_cli` の `release.yml` を登録します。設定完了後、GitHub Actions の Repository variable `NPM_TRUSTED_PUBLISHING_ENABLED` を `true` にすると、以降のリリースで npm の自動公開が有効になります。未設定時は npm の公開ジョブをスキップし、他の配布処理を継続します。`NPM_TOKEN` は使用しません。

APT の公開には GitHub Pages の Source を GitHub Actions に設定する必要があります。

APT ジョブがスキップされた場合など、公開済みの GitHub Release から APT だけを再配布するには、`main` に対して次を実行します。指定したリリースの Linux 成果物とチェックサムを取得し、検証後に deb の生成・署名と Pages への配置を行います。

```bash
gh workflow run publish-apt.yml --ref main -f tag=v0.0.1
```

## ライセンス更新

依存クレートのライセンス文書を更新するには、`cargo-about` 0.9.2 を使います。生成された `THIRD_PARTY_LICENSES.html` もリポジトリへコミットしてください。

```bash
cargo install --locked cargo-about --version 0.9.2 --features cli
cargo about generate --locked --fail --output-file THIRD_PARTY_LICENSES.html about.hbs
```
