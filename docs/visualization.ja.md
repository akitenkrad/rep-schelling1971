[English](visualization.md) | **日本語**

# 可視化 (Python)

Python ツールは `schelling-tools` パッケージにまとまっています．Python 依存管理には [uv](https://docs.astral.sh/uv/) を使用します．ワークスペースルートで `uv sync` すると `tools` 配下の `schelling-tools` パッケージがエディタブルインストールされ，`schelling-tools` コマンドが使えるようになります．

```bash
# 依存パッケージのインストール (workspace ルートで実行)
uv sync

# 可視化を実行 (最新の実行結果を自動参照)
uv run schelling-tools visualize

# アニメーションのフレーム数を制限して高速生成
uv run schelling-tools visualize --max_frames 30 --fps 8

# 1 フレーム 800 ms，最終フレームを 3 秒止める
uv run schelling-tools visualize --frame_ms 800 --hold_last_ms 3000

# アニメーションをスキップして静止画のみ生成
uv run schelling-tools visualize --no_animation

# 特定の実行結果を可視化
uv run schelling-tools visualize --results_dir "$(runvault path --experiment schelling --latest --subcommand run)"
```

`--results_dir` を省略すると `runvault path --experiment schelling --latest --subcommand run` が返す run を対象にします（`runvault` が PATH にある必要があります）．`--subcommand run` を付けているので，sweep の親を掴むことはありません．

**出力ファイル（単一実行）:**

図は run ディレクトリの**外**，`<results_root>/<experiment>/figures/<run_slug>/` に置かれます．`manifest.csv` は `finish()` が確定させるので，run が終わった後に作るものを `artifacts/` に足すとハッシュが付かず，記録と食い違うためです．

```
<results_root>/<experiment>/figures/<run_slug>/
├── animation.gif          ← グリッド進化と指標の推移のアニメーション
├── final.png              ← animation.gif の最終フレームと同じ絵
├── initial_state.png      ← 初期状態のグリッド
├── final_state.png        ← 最終状態のグリッド
├── comparison.png         ← 初期・中間・最終の3ショット比較
└── metrics_timeseries.png ← メトリクス時系列グラフ
```

## スイープ結果の可視化

`schelling-tools visualize-sweep` はスイープの親 run を受け取り，`lineage.parent_run_uid` で親を指す子 run を集めて 1 行 1 条件の表を組み直し，パラメータと最終メトリクスの関係を可視化します（`sweep_summary.csv` はもう書かれません）．1Dスイープ（1パラメータのみ変化）と2Dスイープ（2パラメータが変化）を自動判別します．

```bash
# 最新のスイープを可視化（runvault path --latest --subcommand sweep 経由）
uv run schelling-tools visualize-sweep

# 特定のスイープを指定
uv run schelling-tools visualize-sweep --sweep_dir "$(runvault path --experiment schelling --latest --subcommand sweep)"
```

**主なオプション:**

| オプション | デフォルト | 説明 |
|-----------|-----------|------|
| `--sweep_dir` | `runvault path --latest --subcommand sweep` | スイープの親 run ディレクトリ |
| `--results_root` | `results` | runvault の results ルート |
| `--output_dir` | `<experiment>/figures/<run_slug>/` | 図の保存先 |
| `--no_grid_animation` | off | パラメータ組み合わせ別グリッドアニメーションの生成をスキップ |
| `--grid_seed` | 先頭シード | グリッドアニメーションで使用する seed |
| `--fps` | 5 | グリッドアニメーションの FPS |
| `--frame_ms` | `--fps` から算出 | 1 フレームの表示時間 (ms)．指定すると `--fps` より優先 |
| `--hold_last_ms` | 1 フレーム分 | 最終フレームを表示する合計時間 (ms) |
| `--grid_thresholds` | すべての閾値 | グリッドアニメーションに含める閾値 (カンマ区切り．例: `0.25,0.30,0.70`) |
| `--max_frames` | 0 (全フレーム) | グリッドアニメーションの最大フレーム数 |

**出力ファイル（スイープ）:**

```
<results_root>/<experiment>/figures/<sweep 親の run_slug>/
├── sweep_avg_same_ratio.png  ← 平均同色近隣比率（1D: 折れ線+エラーバー / 2D: ヒートマップ）
├── sweep_pct_no_opposite.png ← 異色近隣なし割合
├── sweep_convergence.png     ← 収束ステップ数
├── sweep_overview.png        ← 4指標の概要パネル（2×2）
└── sweep_grid_animation.gif  ← パラメータ組み合わせ別のグリッド進行アニメーション
                                （sweep を `--snapshot-interval N` (N>0) 付きで実行した場合のみ）
```

- **1Dスイープ**: 折れ線グラフ．複数シードの場合は平均線＋標準偏差のエラーバー＋個別点をプロット．
- **2Dスイープ**: ヒートマップ．セル内に数値をアノテーション．
- **グリッドアニメーション**: 各セルが (τ, vacant_rate) 一組の run のスナップショットを再生する合成 GIF．2D スイープでは行=vacant_rate, 列=threshold で配置．1D スイープでは横一列〜矩形に折りたたんで配置．収束ステップ数の異なる run は最終フレームを保持して同期する．スナップショットが無い run（sweep を `--snapshot-interval 0` で実行した場合）は空セルとして表示される．

## 解析モデル可視化 (BNM / Tipping)

```bash
# BNM (反応曲線・位相図・軌跡・吸引域)
uv run schelling-tools visualize-bnm

# Tipping: run ごとに位相平面を 1 枚
uv run schelling-tools visualize-tipping <run dir>   # 省略時は直近の tipping run
```

`visualize-tipping` は `tipping_analysis.json`・`capacity_line.csv`・反応曲線・`trajectory.csv` を読み，`tipping_phase_plane.png` を 1 枚出力します．同じ run の許容分布やベクトル場は `visualize-bnm --results_dir <run dir>` で描けます．

既定の英語・青赤・単一 run の図は変わりません．第 3 回の Zenn 記事で
使う日本語の 4 図は，`--style zenn-ja` を明示して生成します．Fig. 32 の
住み替え条件と Fig. 30 下の初期値 `(85, 15)` を取り違えないよう，6 個の
run を名前付きで指定します．

```bash
uv run schelling-tools visualize-tipping \
  --style zenn-ja \
  --fig30-upper-run <fig30_upper，住み替え率 0.02 の run> \
  --fig30-lower-run <fig30_lower，初期値 85,15，住み替え率 0.02 の run> \
  --fig31-middle-run <fig31_middle の run> \
  --fig31-lower-run <fig31_lower の run> \
  --fig32-no-turnover-run <fig32，住み替え無しの run> \
  --fig32-turnover-run <fig32，住み替え率 0.02 の run> \
  --output-dir results/figures/zenn_hd62lzdbixrjkx
```

出力は `fig30_phase.png`，`fig31_phase.png`，`fig32_phase.png`，
`fig32_timeseries.png` です．集団 A / B の日本語表記，Hiragino Sans を
第一候補とする日本語フォント，記事用の配色を使います．BNM の描画と
Tipping の既定スタイルには影響しません．

## show-experiment-settings

`schelling-tools show-experiment-settings` は (1) 論文再現実験の定義一覧，または (2) 既存実行結果ディレクトリで使われた設定値を表示します．

```bash
# 論文再現実験 (Fig. 7-17) の定義一覧を表示（reproduce 実行前のプレビュー用）
uv run schelling-tools show-experiment-settings

# 特定の実験キーのみ表示（カンマ区切り可）
uv run schelling-tools show-experiment-settings --only fig11_tau_one_third,fig16_congregationist_min_same_3

# 既存実行結果の設定を表示（直近の run / sweep）
uv run schelling-tools show-experiment-settings --results-dir "$(runvault path --experiment schelling --latest --subcommand run)"
uv run schelling-tools show-experiment-settings --results-dir "$(runvault path --experiment schelling --latest --subcommand sweep)"

# JSON 形式で出力
uv run schelling-tools show-experiment-settings --json
uv run schelling-tools show-experiment-settings --results-dir <run ディレクトリ> --json
```

条件は run ディレクトリの `config.json` の `parameters` にあります（`config.json` は runvault の封筒で，`schema_version` / `run_uid` / `runvault` / `parameters` を持ちます）．run か sweep かは `run.json` の `subcommand` で判別するので，指定するのはどちらでも構いません．

> **注**: runvault 移行前に生成された結果ディレクトリの flat な `config.json` / `sweep_config.json` もそのまま読めます．さらに古い（`config.json` 出力対応前の）結果には設定ファイルが無いため表示できません．

## 出力の解釈

### metrics.csv

各ステップにおける分離度指標を記録したCSVファイルです．

runvault の `metrics.csv` は 1 行 1 値の **long 形式**（`run_uid, step, step_unit, scope, name, value`）です．下表は `name` に現れる指標の一覧で，`schelling-tools` は読み込み時に 1 行 1 ステップの表へ pivot します．なお `converged`（0.0 / 1.0）と `final_iteration` は run 全体を 1 つの値で表す指標なので `scope=run` で書かれ，`step` を持ちません．

| カラム | 説明 | 値の範囲 | 読み方 |
|-------|------|---------|-------|
| `step` | シミュレーションステップ番号 | 0〜 | — |
| `avg_same_ratio` | 全エージェントの平均同色近隣比率 | 0.0〜1.0 | 高いほど分離が進行．ランダム配置では集団比率に近い値（≈0.5），収束時は0.6〜0.9程度になる |
| `avg_same_ratio_a` | 集団Aの平均同色近隣比率 | 0.0〜1.0 | 集団間の分離度の非対称性を確認するために使用 |
| `avg_same_ratio_b` | 集団Bの平均同色近隣比率 | 0.0〜1.0 | 同上 |
| `pct_no_opposite` | 異色近隣を持たないエージェントの割合 | 0〜100 (%) | 高いほど同色のみに囲まれたエージェントが多い＝分離が強い |
| `dissimilarity_index` | 非類似性指数 D（簡易版） | 0.0〜0.5 | 格子全体を1ゾーンとした D = 0.5 × \|a/A − b/B\|．集団サイズが均等なら≈0 |
| `n_dissatisfied` | 不満足エージェント数 | 0〜 | ルール上不満足と判定されたエージェント数．0になると収束 |
| `n_moved` | 移動したエージェント数 | 0〜 | 各ステップで実際に移動が成立した数．0になると収束 |

### 可視化出力 (`<experiment>/figures/<run_slug>/`)

| ファイル | 内容 | 見るポイント |
|---------|------|------------|
| `initial_state.png` | 初期配置のグリッド | ランダム配置であることを確認．青=集団A，赤=集団B，白=空きセル |
| `final_state.png` | 収束後のグリッド | 同色エージェントのクラスター形成を観察．τが低くても顕著な分離が生じる点がSchellingの主要な知見 |
| `comparison.png` | 初期・中間・最終の3ショット比較 | 分離の進行過程を概観．初期のランダム配置から徐々にクラスターが成長する様子を確認 |
| `metrics_timeseries.png` | メトリクス時系列（4パネル） | 左上: 平均同色比率の上昇カーブ，右上: 異色近隣なし割合の推移，左下: 不満足数・移動数の減衰，右下: 非類似性指数D |
| `animation.gif` | グリッド進化のアニメーション | 左パネルでエージェントの移動，右パネルでメトリクスの変化をステップごとに追跡 |

### スイープ可視化出力

| ファイル | 内容 | 見るポイント |
|---------|------|------------|
| `sweep_avg_same_ratio.png` | パラメータ vs 平均同色近隣比率 | τの増加に伴う分離度の上昇カーブ．集団A/Bの差異も確認可能 |
| `sweep_pct_no_opposite.png` | パラメータ vs 異色近隣なし割合 | 完全な同色クラスターに囲まれたエージェントの増加傾向 |
| `sweep_convergence.png` | パラメータ vs 収束ステップ数 | τが中程度（0.4〜0.6）で収束に時間がかかり，高すぎると収束しない傾向 |
| `sweep_overview.png` | 4指標の概要パネル | 全体的なパラメータ感度を一覧で把握 |
| `sweep_grid_animation.gif` | 組み合わせ別グリッド進行アニメーション | 各セルが1つのパラメータ組み合わせの run を再生．パラメータが分離パターン形成にどう影響するかを横並びで比較できる |

### 解析モデル可視化出力 (BNM / Tipping)

| ファイル | 内容 | 見るポイント |
|---------|------|------------|
| `tolerance_schedules.png` | 許容限界 CDF $F_W(R), F_B(R)$ | スケジュール形状（直線型 / 急勾配 / 切片付き）を確認 |
| `reaction_curves.png` | 位相平面 $(W, B)$ 上の反応曲線 + 平衡点 | 放物線の交差点と端点の安定性（● 安定，× 不安定）を視認 |
| `phase_portrait.png` | 反応曲線 + ベクトル場（quiver）+ 平衡点 | 各領域の流れ方向（流入/退出）と平衡点の位置関係 |
| `trajectory.png` | 位相平面上の軌跡 | 初期点（★）から終点（●）への遷移経路．混合均衡へ収束するか端点へ吸い寄せられるか |
| `basin_of_attraction.png` | 初期条件の収束先による色分け（bnm-basin のみ） | 各安定均衡の吸引域の広さ・境界の位置 |
| `tipping_phase_plane.png` | 容量線上のティッピング（tipping のみ）：反応曲線，容量線 $W + B = C$（灰の破線），容量線に沿った W（青）/ B（赤）の満足区間の帯，in-tipping 点（▲）と out-tipping 点（▼），軌道と終点（★．空きがあれば «vacant N» と注記） | B の反応曲線が容量線を切る点（in-tipping），W の反応曲線が容量線を下回る点（out-tipping），W の退出が容量線上で止まるか（Fig. 32），軌道がどう終わるか |

### 典型的な結果の読み方

- **τ=1/3（デフォルト）の場合**: 各エージェントは近隣の1/3以上が同色であれば満足する緩い条件だが，avg_same_ratioは初期の≈0.50から≈0.65以上まで上昇し，マクロレベルでは顕著なクラスターが形成される．これがSchellingの「穏やかな個人選好がマクロな分離を生む」という主張の核心．
- **τ感度解析の非線形性**: Fig. 14 スイープでは，τ=0.35付近までは avg_same がゆるやかに上昇し，τ=0.45–0.55 付近で急峻に 0.80→0.90 に跳ね上がる．Schellingが論文中で強調した「ミクロ選好とマクロ結果の非対応性」の核心的エビデンス．
- **集会選好 vs 分離選好の区別不能性**: `--rule min-same:3` と `--rule ratio:0.4` はほぼ同じ均衡同色比率（≈0.78）を示す．これは論文Fig.16の「集結志向も分離志向もマクロでは同等の分離を生む」という主要知見に対応．
- **統合選好の収束困難性**: `--rule bounded:3:6` では一部のシードで収束が遅く（15ステップ以上），論文が指摘する「dead space 形成」と整合．
- **収束の判定**: `n_dissatisfied=0`（全員が満足）または `n_moved=0`（移動先が見つからない）でシミュレーションが終了する．

#### 解析モデル (BNM / Tipping) の典型結果

- **Fig.18 (直線型, 1:2 比)**: 端点 `(W_max, 0)` と `(0, B_max)` のみが安定．混合均衡 `(21.7, 34.0)` は不安定．「混合は静的には可能だが動的に維持できない」という Schelling の核心的命題に対応．
- **Fig.19 (直線型, R_max=5, 100:100)**: 端点 2 つに加え対称混合均衡 `(80, 80)` が安定．非対称混合 `(25.4, 94.6)` と `(94.6, 25.4)` は不安定．初期 `(50, 50)` から `(80, 80)` へ滑らかに収束する軌跡が見られる．
- **Fig.30〜32 (ティッピング)**: 論文はこれらの図に数値を示していないため，プリセットは各パネルの説明に合うように作った分布である（C=100）．
  - `fig30_upper`：B の帯が容量線全体を覆う（1 人目の B から入る）．住み替え 0.02 で，転出した W の後を B が埋め，b が out-tipping 点の 50 を越えると W が一斉に出て，全 B・満室で終わる．
  - `fig30_lower`：in-tipping 点は b=12.5．(100, 0) からは全 W のまま，(85, 15) からは全 B へ傾く．
  - `fig31_middle`：W の帯がまったく無い．B は 50 人しかおらずエリアを埋められないため，全 B・«vacant 50» で終わる．
  - `fig31_lower`：B は 20 人だけ．W の退出は約 72 で止まり，混合・«vacant 7.6» で終わる．
  - `fig32`：W の反応曲線が多峰．W の帯が b∈[20, 34.35] で再び現れ（W の退出がそこで止まる），(80, 20) で混合・満室のまま止まる．`--turnover 0.02` なら b が 34.35 を越えて全 B へ傾く．
- **basin 解析の見方**: `bnm-basin` で得られる `basin_of_attraction.png` は，各色領域の面積比率がそのまま「ランダム初期化したときに各均衡へ落ちる確率」に対応．Fig.19 では混合均衡の basin が最大（≈ 70%）．
