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

環境変数で指定することもできます。

```bash
export MAONLINE_API_KEY=YOUR_API_KEY
```

検索時は `--key` → `MAONLINE_API_KEY` → 保存済み設定の順で使用します。空の環境変数は無視します。作業ディレクトリの `.env` も読み込みます。`status` は保存済み設定の登録状態を表示します。

## 案件を検索する

```bash
maonline deals --company 楽天
maonline deals --min-acquisition-price-jpy 1000000000000
maonline deals --scheme 株式譲渡 --deal-direction 国内案件 --area 東京都
```

### コマンド一覧

| コマンド | 概要 |
|---|---|
| `deals` | M&A案件を検索します |
| `setup --key API_KEY` | 利用特約への同意後、APIキーを保存します |
| `status`（短縮形 `s`） | 保存済みキーの登録状態と設定・データの保存先を表示します |

`status` はキーそのものを表示しません。`-h` と `--help` の出力内容は同じです。

### 検索条件

複数の条件はすべてを満たす案件に絞り込みます。

| オプション | 内容 |
|---|---|
| `-c, --company COMPANY_NAME` | 買い手・対象・売り手の企業名で曖昧検索 |
| `--min-acquisition-price-jpy YEN` | 取得価額の下限（円） |
| `--max-acquisition-price-jpy YEN` | 取得価額の上限（円） |
| `-s, --scheme SCHEME` | スキーム名で絞り込み |
| `-d, --deal-direction CATEGORY` | `国内案件`、`アウトバウンド`、`インバウンド` |
| `-a, --area AREA` | 当事者の所在地名で絞り込み |
| `--per-page COUNT` | 1ページの件数（1〜200、既定50） |
| `--page PAGE` | 取得ページ（1以上、既定1） |
| `-k, --key API_KEY` | APIキーを明示指定 |

金額は0〜9223372036854775807の整数で、下限は上限以下にします。スキームは `株式譲渡`、`事業譲渡`、`株式交換`、`株式移転`、`株式交付`、`合併`、`会社分割`、`第三者割当増資`、`未定`、`その他` から選びます。

### 検索結果

指定した1ページだけを取得し、`data` と `meta` を持つJSONを標準出力に書き出します。以下は架空の案件です。

```json
{
  "data": [
    {
      "id": 12345,
      "disclosed_on": "2026-06-15",
      "title": "サンプル製造、対象事業を子会社化",
      "scheme": "株式譲渡",
      "sub_schemes": [
        "TOB",
        "MBO"
      ],
      "industry_relationship": "異業種",
      "deal_direction": "国内案件",
      "acquisition_price_jpy": 10000000000,
      "transaction_value_jpy": null,
      "buyer": {
        "name": "サンプル製造",
        "securities_code": "12AB",
        "corporate_number": "0123456789012",
        "industry": "機械",
        "area": "東京都"
      },
      "target": {
        "name": "対象事業",
        "securities_code": null,
        "corporate_number": null,
        "industry": null,
        "area": null
      },
      "seller": {
        "name": "株主",
        "securities_code": null,
        "corporate_number": null,
        "industry": null,
        "area": null
      }
    }
  ],
  "meta": {
    "current_page": 1,
    "next_page": null,
    "prev_page": null,
    "total_pages": 1,
    "total_count": 1
  }
}
```

`meta.total_count` は検索条件に該当する総件数です。`next_page` が数値なら同じ条件と `--page` で続きのページを取得できます。最終ページでは `next_page` が `null` になります。

取得価額と取引総額は別の値です。非公表・未確定などの金額、未収録の公表日・分類・当事者情報は `null` を保持します。証券コードと法人番号は文字列です。TOB/MBO の追加分類は `sub_schemes` 配列で、分類なしは空配列です。

```bash
maonline deals --company 楽天 --per-page 20 --page 2 > deals.json
jq -r '.data[] | [.disclosed_on, .buyer.name, .target.name] | @tsv' deals.json
```

### 0.1.0 の破壊的変更

- `ma-data`・`m` を廃止し、`deals` に統一しました。
- 出力をJSON配列から `data`・`meta` を持つオブジェクトに変更しました。
- 既定の全件取得を廃止し、既定50件の1ページ取得に変更しました。`--limit` は廃止し、`--per-page` を使用します。
- `--min-price`・`--max-price` は `--min-acquisition-price-jpy`・`--max-acquisition-price-jpy` に変更しました。
- `--inout` は `--deal-direction` に変更しました。スキームと国内外区分には日本語ラベルを指定します。
- JSONの項目名と型を新しい案件APIに合わせました。例: `disdate` → `disclosed_on`、`buyer_info.code` → `buyer.securities_code`。

現在の実装は案件一覧の検索に対応します。全件取得オプション、追加の検索条件、案件詳細コマンドは後続の実装対象です。

## 診断ログ

`-v`・`-vv` で詳細を表示し、`-q`・`-qq`・`-qqq` でログを減らします。サブコマンドの前後で指定できます。ログは標準エラーへ出力します。

```bash
maonline -v deals --company ストライク > deals.json
```

## 開発者向け情報

開発環境、テスト、リリース手順は [Development Guide](docs/development.md) を参照してください。

## ライセンス

[Apache License 2.0](LICENSE) で提供します。
