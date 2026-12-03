# Shirabe Meter Suite

Shirabe（調べ）は、放送や音楽制作で使われる各種メーターを、1つの画面で切り替えたり組み合わせたりして表示するためのオーディオメーターです。

VST3 / CLAP プラグインと、DAW なしで動くスタンドアロンアプリの両方として提供します。

> [!NOTE]
> 現在はフェーズ 2（ステレオ解析）までを実装し、フェーズ 3 としてレイアウトプリセット（Standard / Stereo）と日本語 / 英語の表示切り替えを追加しています。
> サンプルピーク、トゥルーピーク、VU、PPM、ラウドネス、リサージュ、L/R ベクタースコープ、ステレオ相関、左右バランスを表示できます。
> 計画は [docs/roadmap.md](docs/roadmap.md)、各メーターが準拠する規格は [docs/standards.md](docs/standards.md) を参照してください。

## 特長（目標）

- 音を一切加工しないパススルー動作で、レイテンシーは 0 です。
- VU、PPM、トゥルーピーク、ラウドネス（ITU-R BS.1770 / EBU R128 / ARIB TR-B32）、リサージュ、相関、ベクタースコープ、スペクトラムを順次実装します。
- サラウンド（5.1 / 7.1）への対応は将来の予定です。
- 画面をタイル状に分割し、各タイルに好きなメーターを割り当てられるようにします。
- 任意のタイル構成とテーマ編集をファイルとして保存・共有できるようにします。
- Windows x64 を最優先とし、macOS と Linux にも対応します。

## 現在できること

| 機能 | 内容 |
|---|---|
| サンプルピークメーター | モノラル / ステレオの各チャンネル、ピークホールド、リセット可能な最大値表示 |
| トゥルーピーク | 4 倍オーバーサンプリング（ITU-R BS.1770 Annex 2 を参照）、チャンネルごとの最大値 |
| VU / PPM | VU（バー／針の切り替え、電圧比例の目盛りと % 目盛り、0 VU の基準レベルを変更可能）と PPM（Type I、EBU 目盛り、BBC 目盛り、IEEE 目盛り）を切り替えて表示 |
| ラウドネス | Momentary、Short-term、Integrated、LRA と各最大値。EBU +9 / +18 目盛り、LUFS / LU 表示、I と LRA の一時停止（ITU-R BS.1770-5、EBU Tech 3341 / 3342。EBU の公式テスト音源の全ケースで確認） |
| 相関・左右バランス | 直近 400 ms の相関を -1〜+1 で、音量差を優勢側と dB で表示 |
| リサージュ | ステレオの L/R を 45° 回転した M/S 表示。±1 を 0 dBFS とする固定スケールと自動ゲイン（最大 +20 dB）の切り替え、0.3 秒の残光、クリップ表示、モノラル入力の明示 |
| ベクタースコープ | L を横軸、R を縦軸に表示する X/Y 表示。リサージュと同じサンプルの別表示で、残光と自動ゲインを共用します。軸には L と R のラベルを表示 |
| レイアウトプリセット | Standard（従来の配置）と Stereo（Peak と Level を左に縦積みし、中央のリサージュを大きく取る配置）を「設定」→「表示」→「配置」で切り替え。計測値とオーディオの経路は変わりません。スタンドアロンでは、レイアウトとテーマ色をバージョン付きの外観プリセットファイルに保存・読み込みできます |
| 表示言語 | 日本語と英語を「設定」→「表示」で切り替え（既定は英語）。共有エディターとスタンドアロンの画面に適用し、計測値と単位、規格名は変わりません。日本語には OS の日本語フォントを使い、フォントがない環境では英語で表示します |
| 目標値プリセット | ARIB TR-B32、EBU R 128、ATSC A/85、Spotify（-14 LUFS）、Apple Podcasts（-16 LKFS）、Custom（目標値・許容範囲・トゥルーピークを指定） |
| リセット | ボタン、メーター部のダブルクリック、ホストの再生開始（オン / オフ可能） |
| テストオシレーター | 入力をサイン波に置き換えて、メーターの校正や動作確認に使えます（初期状態はオフ） |
| 出力形式 | VST3、CLAP、スタンドアロンアプリ |

## ダウンロード

GitHub Actions の各実行結果の Artifacts から、プラットフォームごとのビルドを入手できます。

| Artifact | 中身 |
|---|---|
| `shirabe-windows-x64` | `Shirabe Meter Suite.vst3`、`Shirabe Meter Suite.clap`、`shirabe.exe` |
| `shirabe-linux-x64` | `Shirabe Meter Suite.vst3`、`Shirabe Meter Suite.clap`、`shirabe` |
| `shirabe-macos-arm64` | `Shirabe Meter Suite.vst3`、`Shirabe Meter Suite.clap`、`shirabe`（手動配置用） |
| `shirabe-installer-windows-x64` | `ShirabeMeterSuite-<版>-windows-x64-setup.exe`（署名なしのインストーラー） |
| `shirabe-installer-linux-x64` | `ShirabeMeterSuite-<版>-linux-x64.tar.gz`（`install.sh` つき） |
| `shirabe-installer-macos-arm64` | `ShirabeMeterSuite-<版>-macos-arm64.pkg`、同じ `.pkg` が入った `.dmg`、従来の手動配置用 `.zip`、`SHA256SUMS.txt` |

版は `Cargo.toml` の `[workspace.package] version` です。
Windows のインストーラーは署名していないため、SmartScreen で警告が出ることがあります。

## インストール（Windows）

インストーラーを使うと、プラグインとスタンドアロンアプリがまとめて入ります。

1. `shirabe-installer-windows-x64` の `ShirabeMeterSuite-<版>-windows-x64-setup.exe` を実行します（管理者として実行）。
2. SmartScreen の警告が出た場合は、「詳細情報」から実行を選びます。
3. ホストアプリケーションを再スキャンします。

| 内容 | 場所 |
|---|---|
| VST3 | `%CommonProgramFiles%\VST3\Shirabe Meter Suite.vst3` |
| CLAP | `%CommonProgramFiles%\CLAP\Shirabe Meter Suite.clap` |
| スタンドアロン | `%ProgramFiles%\Shirabe Meter Suite\shirabe.exe` |
| アンインストーラー | 「設定 > アプリ」または `%ProgramFiles%\Shirabe Meter Suite\unins000.exe` |

アンインストールしても `%APPDATA%\Shirabe` の設定は残ります。

インストーラーを使わない場合は、`Shirabe Meter Suite.vst3` フォルダーを `C:\Program Files\Common Files\VST3\` に、CLAP を使う場合は `Shirabe Meter Suite.clap` を `C:\Program Files\Common Files\CLAP\` にコピーします。
スタンドアロンアプリは `shirabe.exe` をそのまま起動します。

## インストール（Linux）

`shirabe-installer-linux-x64` の tar.gz を展開し、`install.sh` を実行します。

```sh
tar -xzf ShirabeMeterSuite-<版>-linux-x64.tar.gz
cd ShirabeMeterSuite-<版>-linux-x64
./install.sh
```

現在のユーザー向けに、次の場所へ入ります。

| 内容 | 場所 |
|---|---|
| VST3 | `~/.vst3/Shirabe Meter Suite.vst3` |
| CLAP | `~/.clap/Shirabe Meter Suite.clap` |
| スタンドアロン | `~/.local/bin/shirabe` |
| アプリケーションメニュー | `${XDG_DATA_HOME:-~/.local/share}/applications/shirabe.desktop` |

`sudo ./install.sh --system` は `/usr/local` の下へ入れます。
削除は同じオプションを付けた `uninstall.sh` で行います。
設定（`~/.config/shirabe`）は残ります。

## インストール（macOS）

Apple Silicon（arm64）専用です。
Actions の `shirabe-installer-macos-arm64` をダウンロードし、展開した中から `.pkg` または `.dmg` のどちらかを使います。

| ファイル | 使い方 |
|---|---|
| `.pkg` | ダブルクリックして macOS のインストーラーを起動します |
| `.dmg` | 開いて、中の `.pkg` をダブルクリックします。アプリをドラッグする方式ではありません |
| 同名の `.zip` | 以前と同じ、手動配置用のアーカイブです。インストーラーは入っていません |

`.pkg` の実行には管理者の認証が必要です。
次の 3 つをまとめてシステム全体にインストールし、ユーザー設定は変更しません。

| 内容 | 場所 |
|---|---|
| スタンドアロン | `/Applications/Shirabe Meter Suite.app` |
| VST3 | `/Library/Audio/Plug-Ins/VST3/Shirabe Meter Suite.vst3` |
| CLAP | `/Library/Audio/Plug-Ins/CLAP/Shirabe Meter Suite.clap` |

インストール後に DAW を再起動し、プラグインを再スキャンします。
以前 `~/Library/Audio/Plug-Ins/` 以下に手動配置したコピーがある場合は、二重に検出しないよう、そのコピーだけを外してください。
手動配置用の ZIP を使う場合は、`.vst3` と `.clap` のバンドルを開かず丸ごと、それぞれ `~/Library/Audio/Plug-Ins/VST3/` と `~/Library/Audio/Plug-Ins/CLAP/` にコピーします。
ZIP 内のスタンドアロンは従来どおり `shirabe` 実行ファイルです。

アプリとプラグインはアドホック署名のみで、Developer ID 署名と Apple の公証は未実施です。
`.pkg` 自体は署名していません。
Gatekeeper や DAW のセキュリティ方針により、インストールや読み込みが拒否されることがあります。
個別の DAW での読み込みと動作は未確認です。

## 設定の使い方

プラグインではヘッダーの「設定」（Settings）を押すと、背面を暗くしたエディター内のダイアログが開きます。
スタンドアロンではツールバーの「設定」を押すと、独立した OS ウィンドウが開きます。
組み込み配色は [WCAG 2.2 のコントラスト基準](docs/design.md#組み込み配色のコントラスト)を参考にしています。
「ラウドネス」では目標値や目盛りを変更でき、目標値プリセットの適用・保存もできます。
メーターやリサージュの設定は「レベルとスコープ」、配置や表示言語の切り替えは「表示」にあります。
「テストオシレーター」を有効にすると、設定を閉じてもヘッダーにテスト音のレベルと周波数が表示されます。
スタンドアロンで外観プリセットを読み込み・書き出しするときは「外観」を選びます。
測定結果の書き出しは引き続きメイン画面から行います。

## スタンドアロンアプリの使い方

スタンドアロンアプリは、入力デバイスの音か、コンピューターで再生中の音を測定します。
画面上部の「Audio API」で WASAPI や ALSA などのオーディオ API を、「Source」で測定する音を選びます。

| Source の項目 | 測定する音 |
|---|---|
| Inputs の各デバイス | マイクやオーディオインターフェースの入力 |
| Playing on this computer の各項目（名前の後ろに `(playing)`） | そのコンピューターで再生中の音 |
| None | 無音（テストオシレーターでの動作確認用） |

再生中の音の取り込み方は OS ごとに異なります。

| OS | 方法 | 注意点 |
|---|---|---|
| Windows | 出力デバイスの WASAPI ループバック（Audio API で WASAPI を選んだときに表示） | 再生ソフトが WASAPI 排他モードや ASIO で出力していると取り込めません。共有モードで再生してください |
| Linux | PulseAudio / PipeWire の出力のモニター | PulseAudio または PipeWire（pipewire-pulse）が動いている必要があります |
| macOS 14.2 以降 | Core Audio のプロセスタップ（システム全体の音） | 初回に「システムオーディオ録音」の許可を求められます。許可しないと無音になります |

いずれの方法でも、測定するのは OS のミキサーを通った後の音です。
システム音など他のアプリの音も含まれ、サンプルレートは出力デバイスの設定に変換された後の値になります。
再生ソフトの音をそのまま測りたいときは、再生ソフトに VST3 / CLAP 版を挿してください。

- デバイスは設定どおりのサンプルレート、チャンネル数、サンプル形式で開きます。
- 音が届かない間（Windows のループバックは再生が止まると何も送りません）は、無音として測定を続けます。
- 選んだ Source と各設定は、次回の起動時にも引き継がれます。

「設定」→「入力」→「入力チャンネル」で、測定に使うチャンネルを選べます。
同じモノラル音が左右に入るマイクでは、ステレオとして測ると BS.1770 のラウドネスがモノラル測定より約 3 LU 高くなります。
この場合は「モノラル（L）」または「モノラル（L+R 平均）」に切り替えてください。

| 設定 | 測定する音 |
|---|---|
| 自動（Auto、既定） | 1 チャンネルならモノラル、2 チャンネル以上なら先頭の 2 チャンネルをステレオで測定 |
| モノラル（L） | 先頭のチャンネル |
| モノラル（R） | 2 番目のチャンネル |
| モノラル（L+R 平均） | 先頭の 2 チャンネルの加算平均 `(L + R) / 2` |

モノラルの音源では、どの設定でもその 1 チャンネルを測定します。
3 チャンネル以上でも L / R は先頭の 2 チャンネル（インデックス 0 / 1）で、それ以外は使いません。
左右が同じ音なら加算平均でレベルは変わらず、無相関なら左右のうちレベルが高い方に比べて最大約 6 dB 下がります。
切り替えると入力を開き直し、現在の測定をリセットします。
入力デバイス、再生音の取り込み、ファイル測定に適用しますが、ファイルを聞くための出力は変えません。
プラグインのチャンネル構成はホストが決めるため、この設定は適用されません。

設定ファイルの場所は次のとおりです。

| OS | 場所 |
|---|---|
| Windows | `%APPDATA%\Shirabe\standalone.json` |
| macOS | `~/Library/Application Support/Shirabe/standalone.json` |
| Linux | `$XDG_CONFIG_HOME/shirabe/standalone.json`（既定は `~/.config/shirabe/`） |

WAV / FLAC を直接測るには、「Source」で `Audio file` を選び、「File」にパスを入力して `Play` を押します。
ファイルをウィンドウにドラッグ＆ドロップして開くこともできます。
「Output」で再生先を選べますが、計測は出力用のサンプルレート変換より前に行うため、再生先やスピーカーの音量を変えてもファイルの測定値は変わりません。

## ドキュメント

- [ドキュメント一覧](docs/README.md)
- [設計](docs/design.md)
- [ロードマップ](docs/roadmap.md)
- [ビルド方法](docs/building.md)
- [変更履歴](CHANGELOG.md)

## ライセンス

| 対象 | ライセンス |
|---|---|
| `crates/shirabe-dsp`（計測ライブラリ） | MIT または Apache-2.0 のいずれかを選択 |
| 上記以外（プラグイン本体、UI、スタンドアロンアプリ） | GPL-3.0-or-later |

ライセンス本文は [`LICENSES/`](LICENSES/) にあります。

このプラグインを使って制作した音声や楽曲には、GPL は適用されません。

VST is a registered trademark of Steinberg Media Technologies GmbH.

## English summary

Settings opens in a separate OS window in the standalone app and in a dimmed, bordered dialog in the plug-in editor.
The built-in palette follows the WCAG 2.2 contrast thresholds for text and meaningful UI elements; custom appearance presets keep their original colours.

Use **Settings → Loudness → Target presets** to save and recall loudness, tolerance, true-peak and VU settings across the VST3/CLAP plug-ins and standalone app.
The read-only presets cover music, podcasts, on-demand video and live streaming, with official figures listed first and commonly cited references marked **unofficial**.
See the [preset table and sources](docs/standards.md#プラットフォーム別の組み込みプリセット).


Shirabe Meter Suite is a pass-through, zero-latency audio metering suite delivered as VST3 and CLAP plug-ins and a standalone application.

It is in early development: sample peak, true peak, VU/PPM, loudness, a Lissajous stereo display, two meter layout presets and versioned appearance preset files for the standalone app are implemented.

Every CI run also builds installer artifacts:

- Windows x64: an Inno Setup installer that puts the VST3 bundle under `%CommonProgramFiles%\VST3`, the CLAP under `%CommonProgramFiles%\CLAP` and the standalone app in Program Files, with a Start menu shortcut and an uninstaller.
- Linux x64: a reproducible tar.gz containing the bundles, the standalone app, `install.sh`/`uninstall.sh` and a desktop entry for `~/.vst3`, `~/.clap` and `~/.local/bin` (or a system prefix).
- macOS arm64: an unsigned `.pkg` that installs the app in `/Applications` and both plug-ins under `/Library/Audio/Plug-Ins`, a `.dmg` containing the same package, and the legacy manual ZIP. The app and plug-ins are ad-hoc signed; Developer ID signing and notarization are deferred. Administrator authorization is required; Gatekeeper and host policies may block installation or plug-in loading.

The Windows installer is unsigned, so SmartScreen may warn. The package version comes from the Cargo workspace version. The Windows installer AppId, macOS receipt ID, and macOS app bundle ID are fixed.

The DSP crate `shirabe-dsp` is MIT OR Apache-2.0; everything else is GPL-3.0-or-later.

Audio you produce with it is not affected by the GPL.
