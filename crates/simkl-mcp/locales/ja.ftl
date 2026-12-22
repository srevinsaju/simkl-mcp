language-name = 日本語
# Open Graph's name for the language, with a territory: https://ogp.me/#optional
og-locale = ja_JP
# xwx.cat in this language, if it has it. Leave it out otherwise.
home-url = https://xwx.cat/jp/

## Every page

to-light = ライトモードに切り替え
to-dark = ダークモードに切り替え

## Landing page

title = Simkl MCP · Simkl のライブラリを Claude で
description = Simkl のウォッチリスト、視聴履歴、評価を Claude で。
# What the link-preview image shows, for people who can't see it.
image-alt = Claude で使う Simkl MCP。「セッション」（Whiplash）を観たか尋ねると、視聴済み・評価 10 の作品カードが表示される

connect-heading = Claude で使う
connect = Claude にカスタムコネクタとして追加し、案内に従って Simkl にログインしてください。

copy = コピー
copy-label = Simkl MCP のアドレスをコピー
copied = コピーしました
copied-status = Simkl MCP のアドレスをコピーしました
copy-failed = コピーできませんでした
copy-failed-status = コピーできませんでした。アドレスを選択してコピーしてください

read-heading = 見られるもの
tool-search = 映画・ドラマ・アニメを名前で検索
tool-get_title = 作品の詳細、関連作品、自分の視聴状況
tool-get_episodes = エピソード一覧と視聴済みの話
tool-trending = いま人気の作品
tool-calendar = まもなく放送・公開される作品
tool-get_library = 自分のライブラリと進み具合、評価
tool-up_next = 視聴中の作品の次のエピソード
tool-get_stats = 視聴時間とステータスごとの作品数

write-heading = 変更できるもの
write-note = あなたが許可した場合だけ変更します。
tool-set_status = 視聴中・視聴予定・保留・視聴済み・中断に変更
tool-mark_watched = 視聴を記録（メモも付けられます）
tool-unmark_watched = 視聴の記録を取り消す
tool-rate = 作品を 1〜10 で評価
tool-unrate = 評価を取り消す

self-host-heading = 自分で動かす
self-host = Rust のバイナリ 1 つと SQLite ファイル 1 つで動きます。自分の Simkl アプリの登録が必要です。
self-host-link = セルフホストの手順（英語）

## Sign-in page. $client is the app that wants access, such as Claude, and
## $host is where the user goes afterwards, such as claude.ai.

consent-title = Simkl に接続
consent-heading = { $client } が Simkl アカウントの利用を求めています
consent-next-step = 次に Simkl でログインすると、{ $host } に戻ります。
consent-read = ライブラリの閲覧
consent-read-detail = ウォッチリスト、視聴履歴、評価、統計
consent-write = ライブラリの変更
consent-write-detail = 視聴の記録、評価、ステータスの変更
consent-deny = 拒否
consent-allow = Simkl に進む
consent-footnote = クライアント { $client } · 戻り先 { $host }

## A sign-in that can't go on

failed-title = ログインできませんでした
failed-expired = このログインは期限切れです。アプリからもう一度始めてください。
failed-simkl = Simkl でのログインに失敗しました。アプリからもう一度始めてください。
failed-write-not-granted = Simkl で変更の許可を得られませんでした。アプリからもう一度始めてください。
failed-internal = 問題が発生しました。アプリからもう一度始めてください。
