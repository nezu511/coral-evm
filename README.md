# Coral

RustでEthereum Virtual Machine (EVM) をゼロから自作するための学習用プロジェクトです。

## 📖 本編（Zenn）

本リポジトリは、以下のZenn本と連動しています。各Dayの詳しい解説や設計思想についてはこちらを参照してください。

**[30日でつくるブロックチェーン](https://zenn.dev/nezu511/books/0a000eaab741a6)**

## ディレクトリ構成

Cargo Workspace機能を利用して、1日ごとの完成コードを個別のパッケージとして管理しています。

- `day02/`: 最小構成のスタックマシン実装
- (随時追加予定)

## 実行方法

リポジトリのルートディレクトリで、実行したいDayのバイナリ名を指定して `cargo run` を行ってください。

```bash
# Day 02 を実行する場合
cargo run --bin day02
```
