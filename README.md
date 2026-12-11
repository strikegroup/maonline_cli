# M&A Online CLI

[M&A Online](https://maonline.jp/) のM&A案件を、当事者、買収金額、スキームなどの条件で検索するCLIツールです。取得結果は JSON 形式で標準出力に書き出します。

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

以下のレスポンス例は、主要なフィールドと検索結果を抜粋しています。

### 楽天が関係するM&A案件を調べる

買い手、対象、売り手のいずれかに指定した企業名を含むM&A案件を検索します。

```bash
maonline deals --company 楽天
```

```json
{
  "data": [
    {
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
| `setup` | API キーを登録します |
| `status` | 設定状態を確認します |

各コマンドの詳細はヘルプで確認できます。

```bash
maonline --help
maonline deals --help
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

### `deals`

企業名、買収金額、スキーム、国内外区分、エリアを組み合わせてM&A案件を絞り込みます。

| オプション | 内容 |
|---|---|
| `-c, --company COMPANY_NAME` | 買い手・対象・売り手の企業名で曖昧検索 |
| `--min-acquisition-price-jpy YEN` | 取得価額の下限を円単位で指定 |
| `--max-acquisition-price-jpy YEN` | 取得価額の上限を円単位で指定 |
| `-s, --scheme SCHEME` | スキーム名で絞り込み（例: 株式譲渡） |
| `-d, --deal-direction CATEGORY` | 国内外区分で絞り込み（国内案件・アウトバウンド・インバウンド） |
| `-a, --area AREA` | 対象エリア名で絞り込み |
| `-k, --key API_KEY` | API キーを明示的に指定する場合 |

### `setup`

```text
maonline setup --key API_KEY
```

利用特約を確認し、同意すると API キーを保存します。

環境変数で指定することもできます。

```bash
export MAONLINE_API_KEY=YOUR_API_KEY
```

検索時は `--key`、`MAONLINE_API_KEY`、保存済み設定の順に使用します。

### `status`

```text
maonline status
```

API キーの登録状態、設定ファイルのパス、データディレクトリを表示します。API キーそのものは表示しません。

### ログ

通信状況を調べる場合は `-v`、ログを減らす場合は `-q` を指定します。ログは標準エラーへ出力します。

```bash
maonline -v deals --company ストライク > deals.json
```

## 開発者向け情報

開発環境の準備、実装構成、テスト、リリース手順は [Development Guide](docs/development.md) を参照してください。

## ライセンス

このソフトウェアは [Apache License 2.0](LICENSE) で提供します。
