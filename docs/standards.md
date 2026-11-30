# 準拠する規格と資料

Shirabe の各メーターが従う規格・資料と、その対応状況をまとめます。
数値はすべて下記の資料の本文で確認したものです。
規格書の本文を入手できず確認できなかった項目は「未確認」と明記しています。

[ドキュメント一覧に戻る](README.md) ・ [README](../README.md)

## 参照した資料

確認に使った資料は次のとおりです（確認日：2026-11-26）。

| 資料 | 版 | 入手 |
|---|---|---|
| ITU-R BS.1770 | -5（2023-11） | ITU から無償で入手 |
| EBU Tech 3341（EBU Mode） | 2023-11 | EBU から無償で入手 |
| EBU Tech 3342（Loudness Range） | 2023-11 | EBU から無償で入手 |
| EBU R 128 | v5（2023-11） | EBU から無償で入手 |
| EBU R 128 s1 | v3（2020-08） | EBU から無償で入手 |
| [EBU R 128 s2](https://tech.ebu.ch/files/live/sites/tech/files/shared/r/r128s2v3_0.pdf)（Loudness in Streaming） | v3.0（2023-11） | EBU から無償で入手 |
| EBU loudness test set | v05（2016-03） | EBU が配布（技術試験用、再配布不可） |
| EBU Tech 3205（EBU 標準 PPM） | 第 2 版 | EBU から無償で入手 |
| EBU R 68（アライメントレベル） | 2000 | EBU から無償で入手 |
| ITU-R BS.645-2 | 1992 | ITU から無償で入手 |
| ARIB TR-B32 | 1.5-E1（英訳、1.5 版の全文） | ARIB から無償で入手。最新の 1.7 版は目次のみ確認 |
| ATSC A/85 | 2013、2026-07 | ATSC から無償で入手 |
| Spotify for Artists「Loudness normalization」 | 2026-11 時点 | 公式ヘルプページ |
| Apple Podcasts for Creators「Audio requirements」 | 2026-11 時点 | 公式ページ |
| Apple Video and Audio Asset Guide | 5.3.19（2026-09） | 公式ページ |
| IEEE Std 152-1991（Audio Program Level Measurement） | 1991（1992 年発行） | 大学図書館経由で IEEE Xplore から入手（本文は再配布不可） |
| IEC 60268-10 / -17 / -18 | — | 有料のため本文は未入手。冒頭のプレビューのみ確認 |
| IEC 61260-1（オクターブバンドフィルター） | 1.0（2014-02） | 有料。IEC / iTeh の公式プレビューで §5.2〜§5.5 を確認 |
| ANSI/ASA S1.11-2014/Part 1 / IEC 61260-1:2014 | 2014 | ANSI Webstore の公式プレビュー（序文、目次、§1〜§2）を確認 |
| VU メーターの原論文（Chinn, Gannett, Morris, Proc. IRE, 1940） | 1940 | 公開されている写しと IEEE Xplore の版 |
| BBC の技術資料（Training Supplement No. 6、R&D Report 1938/13 ほか） | — | BBC が公開 |

## ラウドネス

計算方法は ITU-R BS.1770-5、表示と操作は EBU Tech 3341、LRA は EBU Tech 3342 に従います。

| 項目 | 資料の要件 | Shirabe |
|---|---|---|
| K 特性フィルター | BS.1770 表 1・表 2（48 kHz の係数） | 準拠。アナログ原型から各サンプルレートの係数を求め、48 kHz では表の係数と一致 |
| チャンネルの重み | L / R / C = 1.0、Ls / Rs = 1.41、LFE は除外 | 準拠 |
| ゲーティング | 400 ms ブロック、75 % 重なり、絶対 -70 LUFS、相対 -10 LU | 準拠 |
| M / S | 400 ms / 3 s の矩形窓、ゲートなし | 準拠。窓は 2.5 ms 以下の刻みで移動するため、Max M / Max S も正しく求まる |
| 更新頻度 | S は 10 Hz 以上、I は 1 Hz 以上 | 準拠（2.5 ms 以下ごとに更新） |
| I と LRA の操作 | 開始・一時停止・再開・リセットを I と LRA で同時に行う | 準拠（Pause / Continue / Reset） |
| Max M / Max S | 表示できること。I と同時にリセット | 準拠 |
| PLR | 番組ラウドネスと最大トゥルーピークの差（EBU R 128 s2 p. 5、用語集） | 測定中の最大トゥルーピークから絶対値の Integrated を引きます。一時停止中は保持し、Integrated がないときは `--` を表示します |
| 目盛り | 「EBU +9」（-18〜+9 LU）を既定とし、「EBU +18」（-36〜+18 LU）も選べる | 準拠 |
| 単位 | 絶対値（LUFS）と相対値（LU）の両方を選べる。単位を常に表示 | 準拠。ARIB と ATSC のプリセットでは、各資料の表記に合わせて LKFS と表示 |
| 表示精度 | 小数点以下 1 桁まで | 準拠 |
| LRA の安定表示 | 測定開始から 60 秒間は、値がまだ安定していないことを示す | 準拠（`*` と注記を表示） |
| 最低限の表示 | Integrated、LRA、最大トゥルーピーク | 準拠 |
| 校正 | 1 kHz・-18 dBFS のステレオ正弦波で -18.0 LUFS | 準拠（画面で確認） |
| 適合性テスト | Tech 3341 表 1 のケース 1〜23、Tech 3342 表 1 のケース 1〜6 | すべて許容範囲内（[testing.md](testing.md)） |

EBU Mode の名称は、目標値プリセットに EBU R 128 を選んだときにだけ表示します。
Tech 3341 は EBU Mode の目標値を -23.0 LUFS（0 LU）と定めているためです。

## トゥルーピーク

| 項目 | 資料の要件 | Shirabe |
|---|---|---|
| 方式 | BS.1770 Annex 2：192 kHz 以上へ 4 倍オーバーサンプリング（96 kHz 入力は 2 倍） | 準拠。96 kHz 未満は 4 倍、192 kHz 未満は 2 倍 |
| フィルター | Annex 2 の 48 次 FIR は例示 | 独自のカイザー窓 sinc（1 位相 32 タップ） |
| 許容範囲 | Tech 3341 表 1 のケース 15〜23 で +0.2 / -0.4 dB | すべて範囲内（誤差は -0.17〜0 dB） |

## 目標値プリセット

既存の目標値セレクターには、以下の選択肢があります。

| プリセット | 目標値 | 許容範囲 | 最大トゥルーピーク | 根拠 |
|---|---|---|---|---|
| ARIB TR-B32 | -24 LKFS | ±1 dB | -1 dBTP | TR-B32 §2.1.4、§2.1.5、§2.2.4 |
| EBU R 128 | -23 LUFS | ±1.0 LU（ライブなど目標値に合わせられない場合） | -1 dBTP | R 128 h)、m) |
| ATSC A/85 | -24 LKFS | ±2 dB | -2 dBTP 未満 | A/85 §6 |
| Spotify | -14 LUFS | 定めなし | -1 dBTP 未満 | Spotify for Artists の「Mastering tips」[1] |
| Apple Podcasts | -16 LKFS | ±1 dB | -1 dBFS（トゥルーピーク）以下 | Apple Podcasts for Creators の「Audio levels」（BS.1770-5 で測定）[2] |
| Custom | 利用者が指定（-40〜-5 LUFS、初期値 -14） | 利用者が指定（0〜5 LU、0 は許容範囲なし） | 利用者が指定（-10〜0 dBTP、初期値 -1） | 資料に基づかない値。目標値を公表していないサービス向け |

各プリセットについて、次の点に注意してください。

- ARIB TR-B32 は、サンプルピークメーターで管理する場合の上限を -3 dBFS としています。
- EBU R 128 は、品質管理での測定誤差として ±0.2 LU を認めています。
- ATSC A/85 の 2026 年版は、長尺番組をダイアログゲート付きの BS.1770-1 で測定するよう定めています。Shirabe はダイアログゲートに対応していないため、このプリセットは短尺番組（全体のミックスを測定）の基準に相当します。
- Spotify は、-14 LUFS より大きいマスターでは、トゥルーピークを -2 dBTP 未満にすることを勧めています。[1]
- Custom の初期値は、特定のサービスの値ではありません。

### プラットフォーム別の組み込みプリセット

「Target presets」には、運営元が公表した値（公式）と、複数の独立した二次資料で一致する目安（通説）を分けて表示します。
ここでの「公式」は出典を表し、納品の必須条件とは限りません。
通説は運営元の公式要件ではなく、再生時の処理や納品時の適合を保証しません。
数値や処理はサービス、アプリの設定、配信形式などによって変わることがあります。
以下の資料は 2026-11-30 に確認しました。

| プリセット（用途） | 根拠区分 | 統合ラウドネス | 許容幅 | 最大トゥルーピーク | 資料 |
|---|---|---:|---:|---:|---|
| Spotify（音楽） | 公式 | -14 LUFS | — | -1 dBTP 未満 | Spotify for Artists [1] |
| Apple Podcasts（音声） | 公式 | -16 LKFS | ±1 dB | -1 dBTP 以下 | Apple Podcasts for Creators [2] |
| BBC Podcasts（ポッドキャスト・音声クリップ） | 公式 | -18 LUFS | — | -2 dBTP 以下 | BBC の正規化開始時の告知 [10] |
| ニコニコ動画（投稿動画） | 公式 | -15 LKFS/LUFS | — | 記載なし | ニコニコ運営の技術解説 [11] |
| Apple Music（ステレオ音楽・Sound Check） | 通説 | -16 LUFS | — | -1 dBTP | Dan Murtagh、MasteringBOX [15][16] |
| Amazon Music（ステレオ音楽） | 通説 | -14 LUFS | — | -2 dBTP | Dan Murtagh、MasteringBOX、Sage Audio [15][16][17] |
| TIDAL（ステレオ音楽） | 通説 | -14 LUFS | — | -1 dBTP | Dan Murtagh、MasteringBOX [15][16] |
| Deezer（音楽） | 通説 | -15 LUFS | — | -1 dBTP | Dan Murtagh、MasteringBOX [15][16] |
| YouTube（投稿動画） | 通説 | -14 LUFS | — | -1 dBTP | Dan Murtagh、MasteringBOX [15][16] |
| Twitch Live（ライブ配信のミックス） | 通説 | -14 LUFS | — | -1 dBTP | Dan Murtagh、Patchd [15][18] |

「—」は許容幅の記載がないことを示し、Shirabe では許容範囲を表示しません。
Spotify と Apple Podcasts は、従来どおり既存の `Streaming14`（`stream14`）と `ApplePodcasts`（`applepod`）を選びます。
それ以外は `Custom` に数値を設定し、適用時はどの組み込みプリセットも 0 VU の基準を変更しません。

- Spotify の -14 LUFS は標準の再生時正規化目標とステレオマスターの推奨値で、納品の必須条件ではありません。[1]
- Apple Podcasts の値はエンコード前のポッドキャスト音声向けであり、Apple Music を含む他のサービスには適用しません。[2]
- BBC の告知はポッドキャストと音声クリップ向けで、ライブラジオとオンデマンドの番組本編は対象外です。[10]
- 同資料の 13 LU はラウドネスレンジ（LRA）の値であり、目標ラウドネスの許容幅ではありません。[10]
- ニコニコ動画の -15 LKFS/LUFS は音量を下げる再生時正規化の基準で、ニコニコ生放送向けの仕様ではありません。[11]
- ニコニコ動画にはピーク上限の公表値がないため、Shirabe はクリップ判定用に 0 dBTP を設定します。[11]
- 通説のピーク上限は、主に非可逆エンコードに備える制作上の目安であり、再生時のリミッターの動作を表す数値ではありません。[15][16][18]
- Apple Music の目標値はステレオの Sound Check の目安で、-1.5 dBTP を勧める例もあります。[15][16]
- Amazon Music は -14〜-13 LUFS、ピーク上限は -2〜-1 dBTP と資料によって異なるため、複数の資料が挙げる -14 LUFS と余裕の大きい -2 dBTP を採用しました。[15][16][17]
- YouTube のピーク上限の目安には -2〜-1 dBTP の幅があり、プリセットでは -1 dBTP を採用しました。[15][16]
- Twitch の値はライブ配信のミックスを作る際の目安であり、サービスが -14 LUFS へ正規化するという意味ではありません。[15][18]
- Twitch でも低ビットレートの非可逆エンコードを見込む場合は、より余裕のある -2 dBTP が目安になります。[18]

YouTube のパートナー向けフォーマットと一般向け推奨エンコード設定には、ラウドネス目標やトゥルーピーク上限の数値がありません。[3][9]
Apple Digital Masters の資料は Sound Check の仕組みを説明していますが、ステレオ音楽のラウドネス目標は示していません。[5][6]
Amazon Music と Deezer の公式ヘルプは正規化設定の使い方を説明していますが、目標値を示していません。[7][8]

以下は、用途や測定条件が合わないか、根拠が十分に一致しないため、組み込んでいません。
必要な値が分かっている場合は、Custom と 0 VU を設定してユーザープリセットに保存できます。

- YouTube Music 単独の目標値は、複数の独立した資料で確認できなかったため、投稿動画の値を流用しません。
- Spotify for Creators の公開案内からは、ポッドキャスト固有のラウドネス値を確認できなかったため、音楽の値を流用しません。[12][13]
- SoundCloud は -14 LUFS へ正規化するという資料と、正規化しないという資料があり、採用を見送りました。[15][16][17]
- Voicy、stand.fm、LINE MUSIC、AWA は用途の合う数値が一致する資料を確認できませんでした。
- ACX（Audible 向けオーディオブック）の -23〜-18 dB RMS と -3 dB ピークは、統合ラウドネスとトゥルーピークへ一意に換算できません。[14]
- Netflix の一般的な近接ミックスの -27 LKFS（±2 LU）、-2 dBTP には Shirabe が備えていないダイアログゲートが必要です。[4]
- Netflix に番組全体を測る -24 LKFS（±2 LU）の例外もありますが、ダイアログ率が 15% 未満の近接 Atmos または 5.1 ミックス向けで、Shirabe が対応するモノラル・ステレオ向けではありません。[4]

## VU メーター

VU メーターの要件は IEEE Std 152-1991 の第 2 章（Standard Volume Indicator）で確認しました。
同規格は、技術的な要件が 1953 年版と同じであると述べています。

| 項目 | 資料の要件 | Shirabe |
|---|---|---|
| 動特性（立ち上がり） | 基準の振れを与える正弦波を加えてから、300 ms ±10 % で基準の振れの 99 % に達する（IEEE 152 §2.3.4） | 準拠（2 次系で再現し、テストで確認） |
| 動特性（行き過ぎ） | 1 % 以上 1.5 % 以下（IEEE 152 §2.3.4） | 準拠 |
| 動特性（戻り） | 信号を止めてから、300 ms ±10 % で無信号の位置に戻る（IEEE 152 §2.3.4） | 準拠（テストで確認） |
| 整流 | 全波整流（IEEE 152 §2.2） | 準拠。4 倍（96 kHz 以上は 2 倍、192 kHz 以上はなし）にオーバーサンプリングした信号を整流します。原論文の整流特性（i = k·e^1.2）は再現していません |
| 周波数特性 | 1 kHz との差が 25 Hz〜16 kHz で 0.5 dB 以下、35 Hz〜10 kHz で 0.2 dB 以下（IEEE 152 §2.3.1） | 準拠（44.1 / 48 / 96 kHz でテスト） |
| 反転誤差 | 0.5 vu 以下（IEEE 152 §2.3.8） | 準拠（テストで確認） |
| 目盛り | -20〜+3 vu。図 9 の数字は -20、-10、-7、-5、-3、-2、-1、0、+1、+2、+3 と 0〜100 %（IEEE 152 §2.3.9、図 9） | 準拠 |
| 目盛りの位置 | 0 vu（100）は全目盛りの 2/3〜3/4 の間。0〜100 の目盛りは電圧に比例（IEEE 152 §2.3.9） | 準拠（+3 VU を全目盛りとした電圧比例で、0 VU は全目盛りの 70.8 %） |
| 基準 | アナログでは 0 VU = +4 dBu。デジタルでは 0 VU = -18 dBFS（EBU R 68）または -20 dBFS | 0 VU の基準を -24〜-8 dBFS で設定可能（初期値 -18 dBFS） |
| 表示形式 | 指針式のメーター | バーと指針を切り替え可能。指針は電圧に比例して振れ、+3 VU が全振れ、0 VU がその約 70.8 % です。規格図と同じ外観を再現するものではありません |

## PPM

IEEE Std 152-1991 の第 1 章（Peak-Program Meter）は、PPM の動特性を EBU Tech 3205 の通常モードと同じと定めています。
同規格で確認できた Type II の項目も、次の表に含めています。

| 項目 | 資料の要件 | Shirabe |
|---|---|---|
| Type I のバースト応答 | 10 ms で -1 dB、5 ms で -2 dB、3 ms で -4 dB（IEC 60268-10 を引用した二次資料） | 準拠（許容範囲は未確認のため ±0.5〜1 dB で試験） |
| Type I の降下 | DIN 45406 は 20 dB / 1.5 s、IEC は 20 dB / 1.7 ± 0.3 s | 20 dB / 1.5 s（両方の範囲内） |
| Type I の目盛り | -50〜+5 dB、目盛りは -50、-40、-30、-20、-10、-5、0、+5。0 dB = -9 dBFS | 目盛りの数値と基準は準拠。目盛りの位置は資料で確認できず、近似 |
| Type II のバースト応答 | EBU Tech 3205 表 2：100 ms で 0 dB ±0.5、10 ms で -2 dB ±0.5、5 ms で -4 dB ±0.75、1.5 ms で -9 dB ±1.0、0.5 ms で -17 dB ±2.0 | 準拠（テストで確認） |
| Type II の降下 | Tech 3205：24 dB を 2.8 ± 0.3 s | 準拠 |
| Type II の行き過ぎ | Tech 3205：0.5 dB 以下 | 準拠 |
| Type II の積分時間 | 10 ±2 ms（IEEE 152 §1.3.10） | 準拠（テストで確認） |
| Type II の遅れ時間 | TEST +9 dB の 1 kHz を加えてから +8 dB の表示まで 150 ms 未満（IEEE 152 §1.3.4） | 準拠（テストで確認） |
| Type II の過負荷特性 | TEST +9 dB・1.5 ms のバーストを 10 dB 上げると、表示は 5 dB 以上 10 dB 以下だけ上がる（IEEE 152 §1.3.11） | 準拠（テストで確認） |
| Type II のパルス応答 | 1 ms で TEST を示す単極パルスを短くすると表示が下がり、100 µs では TEST -10 dB 以下（IEEE 152 §1.3.13） | 準拠（テストで確認） |
| Type II の反転誤差 | 0.5 dB 以下（IEEE 152 §1.3.15） | 準拠（テストで確認） |
| EBU 目盛り（Type IIb） | Tech 3205 表 6：-12 / -8 / -4 / TEST / +4 / +8 / +12 が全目盛りの 10 / 22 / 35 / 51 / 67 / 80 / 93 %。+9 にも目盛り。TEST = -18 dBFS（EBU R 68） | 準拠（両端は 0 % と 100 % まで延長） |
| BBC 目盛り（Type IIa） | 1〜7。4 dB 間隔、1 と 2 の間だけ 6 dB。4 = アライメントレベル | 目盛りの値は準拠。資料は「ほぼ対数目盛り」とだけ述べているため、dB に比例して配置 |
| 周波数特性 | TEST の振幅で 25 Hz〜16 kHz の偏差が ±0.2 dB 未満（IEEE 152 §1.3.1）。Tech 3205 は 31.5 Hz〜16 kHz で ±0.3 dB | 準拠（44.1 / 48 / 96 kHz でテスト。オーバーサンプリングした信号を整流） |
| IEEE の目盛り | 最小 24 dB の範囲を dB に比例して 4 dB ごとに目盛る。TEST は範囲の中央。推奨の図 5 は -20〜+4 dB で、TEST は -8 の位置（IEEE 152 §1.3.16、図 5） | 準拠（「PPM IEEE」）。-20〜+4 dB を dB に比例して配置し、4 dB ごとに数字、2 dB ごとに目盛り。動特性は Type II と同じ。TEST（-8 の位置）は -18 dBFS（EBU R 68。IEEE 152 はアナログの 0.775 V rms のみを定めるため、デジタルの基準は EBU 目盛りに合わせました） |

## サンプルピーク

IEC 60268-18 の本文は入手できていません。
二次資料が引用する降下時間（20 dB / 1.7 ± 0.3 s）に合わせ、20 dB / 1.7 s で降下します。
目盛りの位置を定めた資料は見つかっていません。

## スペクトラムと 1/3 オクターブ表示

中心周波数は IEC 61260-1 の式に従います。
1/3 オクターブの帯域は FFT ビンをまとめた表示用の集計で、同規格のクラス 1 / 2 のバンドパスフィルターではありません。

| 項目 | 資料の要件 | Shirabe |
|---|---|---|
| 基準周波数 | 1000 Hz（§5.3） | 1000 Hz |
| オクターブ比 | G = 10^(3/10) = 1.99526（§5.2） | 同じ式 |
| 1/3 オクターブの中心周波数 | 分母が奇数のとき fm = fr·G^(x/b)（§5.4.1） | 同じ式（1000 × 10^(n/10) Hz、20 Hz〜20 kHz の 31 バンド） |
| 公称中心周波数（表示の呼び名） | Annex E が公称中心周波数を定める | 慣用の表記（20、25、31.5 … 20k）を表示に使います。Annex E の本文は確認できていません（未確認） |
| 帯域の端 | §5.6 が定める | 隣り合う中心周波数の幾何中点として計算しています（未確認） |
| フィルタークラス | クラス 1 / 2 の減衰量、実効帯域幅、直線動作範囲などを定める | 準拠しません。FFT ビンの集計による表示です |
| FFT の窓と応答 | 定めなし（表示上の取り決め） | レートに応じた長短 2 種類の周期 Hann 窓、即時アタックと 25 dB/s のリリース |
| レベルの基準 | 定めなし（表示上の取り決め） | ビン中心のフルスケール正弦波を 0 dBFS とします |

低い帯域では 1 バンドの幅が数ビン以下のため、100 Hz 以下のバンドは目安です。
FFT 表示では個々のビンを確認できますが、規格に適合した帯域レベルが必要な場合は適合した測定器を使用してください。

## サイドチェーンのリファレンス比較

リファレンスとの比較は、ITU-R BS.1770 のラウドネスを 2 台使って行います。
窓（400 ms / 3 s）とゲーティング（絶対 -70 LUFS、相対 -10 LU）はメインの計測と同じで、2 台目は独立した状態を持ちます。
差分（メイン − リファレンス、LU）の表示方法を定めた規格は確認していません。
そのため、差分は表示上の取り決めとして扱い、準拠する規格を主張しません。
サイドチェーンの音声はメインの出力に混ぜません。

## 未確認の項目

次の項目は、資料の本文で確認できていません。

| 項目 | 理由 | 対応 |
|---|---|---|
| IEC 60268-10 Type I の許容範囲と目盛り位置 | 規格書が有料 | 規格書を入手できれば確認します |
| IEC 60268-18 の積分時間、目盛り | 規格書が有料。二次資料の記述が食い違う | 同上 |
| ARIB TR-B32 1.7 版の追加資料（配信向けの搬入基準） | 本文が有料 | 1.5 版の英訳の内容に従います |
| ベクタースコープの軸の向きと目盛り | 準拠する規格を確認していない | 表示上の取り決めとして、横軸を L、縦軸を R、各軸の ±1 を 0 dBFS としています。規格への準拠は主張しません |
| ラウドネス履歴の表示区間と軸 | 準拠する規格を確認していない | 表示上の取り決めとして、100 ms ごとの M / S を 3 分間、右端を最新として表示します。規格への準拠は主張しません |
| リファレンス比較の差分表示 | 差分の表示方法を定めた規格が見つかっていない | 表示上の取り決めとして、メイン − リファレンスを LU で符号付きで表示します。規格への準拠は主張しません |
| IEC 61260-1 の公称中心周波数（Annex E）、帯域端（§5.6）、フィルタークラスの要件 | 規格書が有料で、公式プレビューには §5.5 までしか含まれない | 中心周波数だけ式に従い、帯域端は幾何中点、1/3 オクターブは FFT ビンの集計として表示します。クラス 1 / 2 のフィルターへの準拠は主張しません |

## Sources

[1] https://support.spotify.com/us/artists/article/loudness-normalization — Loudness normalization on Spotify
[2] https://podcasters.apple.com/support/893-audio-requirements — Audio requirements — Apple Podcasts for Creators
[3] https://support.google.com/youtube/answer/4603579?hl=en — Video and audio formatting specifications — YouTube Help
[4] https://studiopartner.netflix.net/studio/branded-sound-mix-spec-and-best-practices — Sound Mix Specifications and Best Practices — Netflix
[5] https://www.apple.com/apple-music/apple-digital-masters — Apple Digital Masters
[6] https://www.apple.com/apple-music/apple-digital-masters/docs/apple-digital-masters.pdf — Apple Digital Masters (PDF)
[7] https://digprjsurvey.amazon.co.uk/csad/help/node/TgG1d8mPjGwf885hRP — Turn On Loudness Normalization for Amazon Music Playback
[8] https://support.deezer.com/hc/en-gb/articles/360005369938-Volume-Normalization-on-Deezer — Volume Normalization on Deezer
[9] https://support.google.com/youtube/answer/1722171?hl=en — YouTube recommended upload encoding settings
[10] https://bbc.co.uk/blogs/internet/entries/b4532933-cc34-454f-a7b9-61bd5fe9bd7e — BBC Internet Blog: Normalising our loudness
[11] https://ch.nicovideo.jp/nicotalk/blomaga/ar1848078 — ニコニコ運営：ニコニコ動画のラウドネスノーマライゼーション
[12] https://support.spotify.com/us/creators/article/podcast-specification-doc — Spotify for Creators: Podcast specification doc
[13] https://support.spotify.com/us/creators/article/video-specs — Spotify for Creators: Video specs
[14] https://www.acx.com/mp/blog/mastering-audiobooks-with-alex-the-audio-scientist — ACX: Mastering Audiobooks with Alex the Audio Scientist
[15] https://danmurtagh.com/lufs-loudness-standards — Dan Murtagh: LUFS Loudness Standards
[16] https://www.masteringbox.com/fr/learn/mastering-for-streaming — MasteringBOX: Mastering for Streaming
[17] https://www.sageaudio.com/articles/mastering-for-streaming-platform-loudness-and-normalization-explained — Sage Audio: Mastering for Streaming
[18] https://patchd.studio/learn/lufs-targets-for-streaming-and-podcasts — Patchd: LUFS Targets for Streaming and Podcasts
