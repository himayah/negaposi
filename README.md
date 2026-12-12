# negaposi — フィルムスキャン画像管理アプリ

フィルムをスキャンした画像をフォルダ単位で閲覧・簡易加工・保存するためのデスクトップアプリです。
サムネイル一覧表示、フルスクリーンでの拡大表示、色反転(ネガポジ反転)・白黒化・回転・左右反転の加工、
加工結果の別フォルダへの保存をサポートします。

## このプロジェクトについて

本プロジェクトのドキュメントおよびコード(仕様書、Python試作版、Rust移植版、マニュアル、本READMEを含む)は、
[Claude Code](https://claude.com/claude-code)(Anthropic社のAIコーディングエージェント)によって生成されました。

- 基本仕様・詳細仕様の作成
- Pythonによる試作実装とテスト
- Rust(egui/eframe)への移植とテスト
- コードレビュー・ドキュメントレビュー
- マニュアル・本README

のすべての工程をAIが担当し、各段階で人間(リポジトリ所有者)が内容を確認・承認しながら進めました。

## ドキュメント

- [基本仕様書](./docs/basic_spec.md)
- [詳細仕様書](./docs/detailed_spec.md)
- [操作マニュアル](./docs/manual.md)

## ディレクトリ構成

```
.
├── docs/     仕様書・マニュアル
├── python/   Python試作版(Tkinter)
└── rust/     Rust移植版(egui/eframe)
```

### Python試作版

初期検証用のプロトタイプです。実行には `python/requirements.txt` の依存をインストールしてください。

```
pip install -r python/requirements-dev.txt
python python/main.py
```

### Rust版(最終版)

Windows用の実行ファイルを生成できます。

```
cd rust
cargo build --release
```

生成された `rust/target/release/negaposi.exe` を実行してください。使い方は[操作マニュアル](./docs/manual.md)を参照してください。

## 対応ファイル形式

JPEG、PNG、TIFF、BMP(拡張子の大文字・小文字は区別しません)。

## ライセンス

このプロジェクトは [Apache License 2.0](./LICENSE) の下で公開されています。
