# M&A Online CLI

[M&A Online](https://maonline.jp/) のM&A案件を、当事者、買収金額、スキームなどの条件で検索するCLIツールです。取得結果は JSON 形式で標準出力に書き出します。

## 案件の検索と詳細取得（REST v2 対応版）

このチェックアウトから実行するには Rust と Cargo を使います。

```bash
cargo run --locked -- deals --help
```

インストールして使う場合は、このディレクトリで `cargo install --locked --path .` を実行します。認証には「セットアップ」の API キーを使います。次の例は REST v2 を提供するサーバーで利用できます。

```bash
maonline deals --deal-direction 国内案件 --scheme 株式譲渡 --min-acquisition-price-jpy 1000000000 --limit 5
maonline deals --sub-scheme TOB --sub-scheme MBO --industry-relationship 同業種 --limit 10
maonline deals --scheme 合併 --scheme 事業譲渡 --no-sub-schemes --limit 5
maonline deals --buyer トヨタ --industry 輸送用機器 --party-role 対象企業・事業 --limit 5
maonline deal 123
```

`deals` は検索結果を JSON 配列で返します。結果に含まれる `id` を `deal` に渡すと、1 件の案件詳細を JSON オブジェクトで取得できます。`buyer` は買い手、`seller` は売り手、`target` は対象企業・事業です。`ma-data` は従来の REST v1 に接続します。

| `deals` の条件 | 使い方 |
| --- | --- |
| `--company-name`、`--keyword` | 企業名、またはタイトルや証券コードなどの語で検索 |
| `--buyer`、`--target`、`--seller` | 名称を照合する当事者を指定 |
| `--disclosed-from`、`--disclosed-to`、`--disclosed-month` | 開示日の範囲（YYYY-MM-DD）、開示月（1〜12） |
| `--min-acquisition-price-jpy`、`--max-acquisition-price-jpy` | 買収金額の下限・上限（円） |
| `--min-transaction-value-jpy`、`--max-transaction-value-jpy` | 取引総額の下限・上限（円） |
| `--scheme`、`--sub-scheme` | 主スキーム名、付加条件。TOB と MBO の両方を指定するには `--sub-scheme` を繰り返す |
| `--no-sub-schemes` | サブスキームが設定されていない案件を指定。省略時はサブスキームを問わず検索 |
| `--industry-relationship` | 同業種、異業種、区分不明 |
| `--deal-direction` | 国内案件、アウトバウンド、インバウンド |
| `--area`、`--industry`、`--party-role` | 所在地、業種中分類名、これらを照合する当事者（買い手、対象企業・事業、売り手） |
| `--limit`、`--page` | 1 ページの件数（1〜200）とページ番号（1 始まり）。件数を省略するか 0 を指定すると全ページを取得 |
| `--key` | 今回の検索・取得に使う API キー |

`--scheme`、`--industry-relationship`、`--deal-direction`、`--area`、`--industry`、`--disclosed-month` を繰り返すと、同じ条件の候補のいずれかに一致する案件を返します。種類の異なる条件を指定すると、両方に一致する案件を返します。

## 公開版のインストール

### Cargo

```bash
cargo install --locked maonline_cli
```

### Homebrew

```bash
brew install strikegroup/tap/maonline
```

### npm

```bash
npm install --global maonline-cli
```

### APT（Ubuntu / Debian）

```bash
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://strikegroup.github.io/maonline_cli/apt/maonline-cli-archive-keyring.gpg \
  | sudo tee /etc/apt/keyrings/maonline-cli-archive-keyring.gpg > /dev/null
echo "deb [arch=$(dpkg --print-architecture) signed-by=/etc/apt/keyrings/maonline-cli-archive-keyring.gpg] https://strikegroup.github.io/maonline_cli/apt stable main" \
  | sudo tee /etc/apt/sources.list.d/maonline-cli.list > /dev/null
sudo apt update && sudo apt install maonline-cli
```

## 利用規約

[M＆A Online Research Kit利用特約](https://maonline.jp/pages/policy_researchkit) に従って本ツールを利用してください。

## セットアップ

M&A Online の管理者から API キーを取得し、最初に登録します。

```bash
maonline setup --key YOUR_API_KEY
```

環境変数で指定することもできます。

```bash
export MAONLINE_API_KEY=YOUR_API_KEY
```

検索時は `--key` → `MAONLINE_API_KEY` → 保存済み設定の順で使用します。空の環境変数は無視します。作業ディレクトリの `.env` も読み込みます。`status` は保存済み設定の登録状態を表示します。

通信状況を調べる場合は `-v`、ログを減らす場合は `-q` を指定します。診断ログは標準エラーへ、検索結果のJSONは標準出力へ出力します。

```bash
maonline -v ma-data --company ストライク > ma_data.json
```

## 既存の `ma-data`（REST v1）の使用例

以下のレスポンス例は、主要なフィールドと検索結果を抜粋しています。

### 楽天が関係するM&A案件を調べる

買い手、対象、売り手のいずれかに指定した企業名を含むM&A案件を検索します。

```bash
maonline ma-data --company 楽天
```

```json
[
  {
    "disdate": "2018-01-29",
    "title": "楽天＜4755＞、野村HD＜8604＞傘下の朝日火災をTOBで買収へ",
    "price": 44998391232,
    "total": 44998391232,
    "maoscheme": "4",
    "maoschemename": "株式譲渡",
    "maoschemesub": "1",
    "maoschemesubname": "ＴＯＢ",
    "inout": "IN-IN",
    "buyer_info": {
      "name": "楽天(株)",
      "code": "4755",
      "industry": "IT・ソフトウエア",
      "area": "東京都"
    },
    "target_info": {
      "name": "朝日火災海上保険(株)",
      "code": "",
      "industry": "証券・商品先物",
      "area": "東京都"
    },
    "seller_info": {
      "name": "野村ホールディングス(株)",
      "code": "8604",
      "industry": "証券・商品先物",
      "area": "東京都"
    }
  }
]
```

### 1兆円以上の規模のM&A案件を抽出する

買収金額の下限を指定して、大型案件を絞り込みます。

```bash
maonline ma-data --min-price 1000000000000
```

```json
[
  {
    "disdate": "2025-06-03",
    "title": "トヨタグループ、豊田自動織機＜6201＞をTOBで非公開化",
    "price": 5920924771888,
    "total": 5920924771888,
    "maoscheme": "4",
    "maoschemename": "株式譲渡",
    "maoschemesub": "1",
    "maoschemesubname": "ＴＯＢ",
    "inout": "IN-IN",
    "buyer_info": {
      "name": "トヨタ不動産(株)",
      "code": "",
      "industry": "住宅・不動産",
      "area": "東京都"
    },
    "target_info": {
      "name": "(株)豊田自動織機",
      "code": "6201",
      "industry": "輸送用機器",
      "area": "愛知県"
    },
    "seller_info": {
      "name": "株主",
      "code": "",
      "industry": "",
      "area": ""
    }
  }
]
```

## コマンドリファレンス

### コマンド一覧

| コマンド | 短縮形 | 概要 |
|---|---|---|
| `deals` | － | 日本語の条件で REST v2 の案件を検索します |
| `deal ID` | － | REST v2 の案件詳細を取得します |
| `ma-data` | `m` | REST v1 の案件を検索します |
| `setup` | － | API キーを登録します |
| `status` | `s` | 設定状態を確認します |

各コマンドの詳細はヘルプでも確認できます。`-h` と `--help` の出力内容は同じです。

```bash
maonline --help
maonline deals --help
maonline deal --help
maonline ma-data --help
```

### 検索結果の件数・ページ指定

`ma-data` では、次のオプションを使えます。

| オプション | 内容 |
|---|---|
| `-l, --limit COUNT` | 1ページの取得件数（1〜200）。未指定または `0` は全件取得 |
| `-p, --page PAGE` | 取得するページ番号（1以上、既定は1） |

`--limit` が1以上の場合は指定ページだけを取得し、後続ページは取得しません。`--limit` が未指定または `0` の場合、`--page` は1のみ指定できます。出力はJSON配列です。

```bash
maonline ma-data --company 楽天 --limit 20 --page 2
```

### `ma-data`

企業名、買収金額、スキーム、国内外区分、エリアを組み合わせてM&A案件を絞り込みます。

| オプション | 内容 |
|---|---|
| `-c, --company COMPANY_NAME` | 買い手・対象・売り手の企業名で曖昧検索 |
| `--min-price YEN` | 買収金額の下限を円単位で指定 |
| `--max-price YEN` | 買収金額の上限を円単位で指定 |
| `-s, --scheme CODE` | M&Aスキームコードで絞り込み |
| `-i, --inout CATEGORY` | 国内外区分で絞り込み |
| `-a, --area AREA` | 対象エリア名で絞り込み |
| `-k, --key API_KEY` | API キーを明示的に指定する場合 |

買収金額は下限が上限以下になるよう指定します。

### `setup`

```text
maonline setup --key API_KEY
```

利用特約のURLと同意確認を表示し、同意すると M&A Online API キーを登録します。再登録時も同意確認を行います。

### `status`

```text
maonline status
```

API キーの登録状態、設定ファイルのパス、データディレクトリを表示します。API キーそのものは表示しません。

## 開発者向け情報

開発環境の準備、実装構成、テスト、リリース手順は [Development Guide](docs/development.md) を参照してください。

## ライセンス

このソフトウェアは [Apache License 2.0](LICENSE) で提供します。
