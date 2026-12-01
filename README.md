# Configuration Batch Exporter

[日本語](README.md) · [English](README.en.md)

SolidCraftで、開いている設計の構成をまとめてSTEPに書き出す非公式プラグインです。構成を一つずつ切り替える作業を、一覧からの複数選択と一括出力に置き換えます。

**検証環境** Windows版 SolidCraft 0.52.0 / プラグイン v0.2.4

## インストール

1. このリポジトリの **Releases** で v0.2.4 を開き、Assetsから `ConfigurationBatchExporter_0.2.4_Install.zip` をダウンロードします。
2. SolidCraftの **環境設定 → プラグイン → プラグインをインストール** で、ZIPを展開せずに選びます。
3. `exports` の読み書き権限を与えるフォルダを指定します。ここがSTEPの出力先になります。

## 使い方

1. 対象の設計を開き、構成をアクティブにします。
2. リボンの **open-configurations** を押して、右側の構成一覧を開きます。
3. 対象の構成をクリックします。複数選択は **Ctrl＋クリック** です。
4. **Export selected** で選択した構成を、**Export all** で全構成を出力します。設計や構成を変更したら **Refresh** で一覧を更新します。

構成ごとに `設計名_構成名.step` を出力します。同名ファイルがある場合は `(1)`、`(2)` と連番を付けます。プラグインはネットワーク通信を行いません。

## 注意点

- 対象構成を全件チェックしてから書き出します。構成の再生成に失敗した場合は、STEPを出力する前に中止します。
- 書き出し開始後に失敗・キャンセルした場合は、書き出し済みや処理中のSTEPが残ることがあります。失敗ログのファイル保存は未対応です。
- 同じ出力先を他の処理と同時に使用すると、ファイル名の確認と書き込みの間に競合する可能性があります。
- 成功時は元の構成に戻ります。SolidCraftのUndo履歴に1件追加される場合があります。

## ビルドと検証

PowerShell 7、Rustの `wasm32-unknown-unknown` ターゲット、`wasm-tools`、SolidCraft CLI 0.52.0を使います。SolidCraftのソースディレクトリを指定してビルドします。

```powershell
.\build-and-test.ps1 -SolidCraftSource <SolidCraftのソースディレクトリ>
```

公式テスト17件とSTEP再取込40件を確認済みです。20構成、一つの設計に複数ボディを含むモデル、アセンブリを検証しました。詳細は [Verification.md](Verification.md) を参照してください。

## ライセンス

プラグインは [MIT](LICENSE) で配布します。SolidCraft由来のインターフェースと依存ライブラリの表記は [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md) にまとめています。
