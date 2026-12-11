# M&A Online CLI

[M&A Online](https://maonline.jp/) のM&A案件を、当事者、買収金額、スキームなどの条件で検索し、案件の詳細を取得できるCLIツールです。取得結果は JSON 形式で標準出力に書き出します。

```bash
maonline deals --company 楽天
```

## インストール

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

## ユースケース

以下の出力例は、検索結果の一部を抜粋しています。

### 楽天が関係するM&A案件を調べる

買い手、対象、売り手のいずれかに指定した企業名を含むM&A案件を検索します。

```bash
maonline deals --company 楽天
```

```json
{
  "data": [
    {
      "id": 12345,
      "disclosed_on": "2018-01-29",
      "title": "楽天＜4755＞、野村HD＜8604＞傘下の朝日火災をTOBで買収へ",
      "buyer": {
        "name": "楽天(株)"
      },
      "target": {
        "name": "朝日火災海上保険(株)"
      },
      "seller": {
        "name": "野村ホールディングス(株)"
      }
    }
  ]
}
```

気になる案件が見つかったら、検索結果の `id` を指定して、本文や出典URLを取得できます。

```bash
maonline deal 12345
```

### 1兆円以上の規模のM&A案件を抽出する

買収金額の下限を指定して、大型案件を絞り込みます。

```bash
maonline deals --min-acquisition-price-jpy 1000000000000
```

```json
{
  "data": [
    {
      "disclosed_on": "2025-06-03",
      "title": "トヨタグループ、豊田自動織機＜6201＞をTOBで非公開化",
      "acquisition_price_jpy": 5920924771888
    }
  ]
}
```

### 異業種間のTOB案件を調べる

株式譲渡のうち、異業種間でTOBを伴う案件を検索します。

```bash
maonline deals --scheme 株式譲渡 --industry-relationship 異業種 --sub-scheme TOB
```

### 買い手と公表期間を指定する
トヨタが買い手となった案件を、公表日の範囲で絞り込みます。

```bash
maonline deals --buyer トヨタ --disclosed-from 2025-01-01 --disclosed-to 2025-12-31
```

### 検索結果をファイルに保存する

リダイレクトで、検索結果のJSONを保存できます。

```bash
maonline deals --company 楽天 > deals.json
```

## コマンドリファレンス

### コマンド一覧

| コマンド | 概要 |
|---|---|
| `deals` | M&A案件を検索します |
| `deal ID` | 案件IDを指定して詳細を取得します |
| `setup` | API キーを登録します |
| `status` | 設定状態を確認します |

各コマンドの詳細はヘルプで確認できます。

```bash
maonline --help
maonline deals --help
maonline deal --help
```

### 検索結果の件数・ページ指定

検索結果は既定で50件取得します。件数やページは次のオプションで指定できます。

| オプション | 内容 |
|---|---|
| `--per-page COUNT` | 1ページの取得件数（1〜200、既定は50） |
| `--page PAGE` | 取得するページ番号（1以上、既定は1） |

```bash
maonline deals --company 楽天 --per-page 20 --page 2
```

### ほかの検索条件

| オプション | 内容 |
|---|---|
| `--keyword TEXT` | 当事者名・証券コード・案件タイトルなどを検索 |
| `--min-transaction-value-jpy YEN` / `--max-transaction-value-jpy YEN` | 取引総額の下限・上限（円） |
| `--deal-direction CATEGORY` | 国内案件・アウトバウンド・インバウンドで絞り込み |
| `--area AREA` | 当事者の所在地名で絞り込み |

検索条件の一覧と組み合わせ方は `maonline deals --help` で確認できます。

### `setup`

```text
maonline setup --key API_KEY
```

利用特約を確認し、同意すると API キーを保存します。

環境変数で指定することもできます。

```bash
export MAONLINE_API_KEY=YOUR_API_KEY
```

なお、検索時は `--key`、`MAONLINE_API_KEY`、保存済み設定の順に使用します。

### `status`

```text
maonline status
```

API キーの登録状態、設定ファイルのパス、データディレクトリを表示します。

## 開発者向け情報

開発環境の準備、実装構成、テスト、リリース手順は [Development Guide](docs/development.md) を参照してください。

## ライセンス

このソフトウェアは [Apache License 2.0](LICENSE) で提供します。
