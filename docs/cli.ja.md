[English](cli.md) | **日本語**

# Rust CLI

`schelling-simulation` クレートは `run` / `sweep` / `bnm` / `bnm-basin` / `tipping` のサブコマンドを持つ CLI を公開しています．まず `cargo build --release` でビルドし，ワークスペースルートから `cargo run --release -- <サブコマンド> ...` で実行します．

## run（空間近接モデル）

2次元グリッド上のエージェント動学．

```bash
# ビルド
cargo build --release

# 標準設定で実行 (13×16グリッド, τ=1/3, seed=42)
cargo run --release

# パラメータを指定して実行
cargo run --release -- run \
    --rows 20 --cols 20 \
    --threshold 0.5 \
    --seed 42 \
    --output-dir results
```

**主なオプション:**

| オプション | デフォルト | 説明 |
|-----------|-----------|------|
| `--rows` | 13 | グリッド行数 |
| `--cols` | 16 | グリッド列数 |
| `--n-a`, `--n-b` | 0 (自動) | 各集団のエージェント数（0なら `--vacant-rate` から等数で自動計算） |
| `--threshold` | 0.333 | 許容限界 τ（`--rule` 未指定時のみ使用） |
| `--rule` | — | 満足判定ルール文字列（後述） |
| `--move-mode` | `standard` | 移動運用モード（後述）: `standard` / `strict` |
| `--move-strategy` | `nearest` | 移動先選択戦略: `nearest` / `best-local` |
| `--vacant-rate` | 0.30 | 空き地率 |
| `--seed` | — | 乱数シード |
| `--snapshot-interval` | 1 | スナップショット保存間隔（0=保存しない） |
| `--output-dir` | `results` | 出力先ディレクトリ |

### 満足判定ルール (`--rule`)

論文の3種類の選好形式を `--rule` フラグで切り替えられます．未指定時は `--threshold` から `ratio` ルールが構築されます．

| ルール | 形式 | 意味 | 対応論文図 |
|---|---|---|---|
| 分離型 | `ratio:X` | 同色近隣比率 ≥ X | Fig. 7–14（デフォルト） |
| 集会型 | `min-same:N` | 同色近隣の絶対数 ≥ N | Fig. 16 |
| 統合型 | `bounded:L:H` | 同色近隣の絶対数が L–H の範囲 | Fig. 17 |

```bash
# 分離型（既存動作と等価）
cargo run --release -- run --rule ratio:0.333

# 集会選好（同色が絶対数3人以上で満足）
cargo run --release -- run --rule min-same:3

# 統合選好（同色が3〜6人なら満足，多すぎても移動する）
cargo run --release -- run --rule bounded:3:6
```

### 移動運用モード (`--move-mode`)

論文はエージェントの移動形式を 2 種類に区別しています．

| モード | 意味 | 対応論文図 |
|---|---|---|
| `standard` | 緩運用: 不満足なエージェントのみ移動（デフォルト） | Fig. 9–14 |
| `strict` | 厳格運用: 不満足者に加えて，満足しているエージェントも同色比率を厳密に改善できる空きセルへ投機的に移動する | Fig. 8 |

```bash
# 厳格運用 (Fig. 8): 緩運用よりはるかに鋭い分離が起こる
cargo run --release -- run --threshold 0.5 --move-mode strict
```

厳格運用では満足者がより同質な近隣を求め続けるため，緩運用より分離度が著しく高くなります．不満足移動も投機移動も発生しなくなった時点で停止します．

### 移動先選択戦略 (`--move-strategy`)

移動するエージェントがどの満足できる空きセルを選ぶかを制御します．

| 戦略 | 意味 | 対応論文図 |
|---|---|---|
| `nearest` | チェビシェフ距離昇順で最初に満足できる空きセル（デフォルト） | Fig. 7–14 |
| `best-local` | 満足できる全空きセルのうち移動後同色比率が最大のセル（同比率は近い順→行優先順で先勝ち） | Fig. 12 |

`best-local` は少数派が最も同質な区画へ寄り集まるよう働き，不等数 (Fig. 12) の少数派クラスタ比率を論文値 (> 80%) に近づけます．

```bash
# 不等数 (Fig. 12), best-local 戦略で少数派クラスタを締める
cargo run --release -- run --n-a 97 --n-b 49 --threshold 0.333 --move-strategy best-local
```

`--move-mode` と `--move-strategy` は独立で，併用できます．`sweep` サブコマンドは常に `standard` / `nearest` を用います．

**出力ファイル:**

各実行は runvault の run ディレクトリとして保存されます．run ディレクトリが出力先そのものなので，タイムスタンプ付きの `latest` シンボリックリンクは作りません．直近の完了 run のパスは `runvault` に聞きます．

```bash
runvault path --experiment schelling --latest --subcommand run
```

```
results/
└── schelling/                                     ← experiment
    ├── latest_finished -> run_20260405_153000_...  ← 最後に完了した run
    ├── run_20260405_153000_9f2c41ab_3b1d/          ← <subcommand>_<時刻>_<cfg8>_<exec4>
    │   ├── run.json                                ← メタデータ (git commit / 環境 / 論文情報)
    │   ├── config.json                             ← 封筒．実験条件は ["parameters"] の下
    │   ├── metrics.csv                             ← long 形式 (step / scope / name / value)
    │   ├── status.json                             ← 終了状態と所要時間
    │   ├── manifest.csv                            ← artifacts/ と logs/ のハッシュ
    │   └── artifacts/
    │       └── snapshots/
    │           ├── step_00000.csv                  ← 初期状態
    │           └── ...
    ├── run_20260405_160000_.../
    │   └── ...
    └── figures/                                    ← 可視化スクリプトの出力 (run の外)
        └── run_20260405_153000_9f2c41ab_3b1d/
            ├── metrics_timeseries.png
            └── ...
```

作図は run が終わった後に走るので，run ディレクトリの**外**（`<experiment>/figures/<run_slug>/`）に出します．`manifest.csv` は `finish()` が確定させるため，後から `artifacts/` に足したファイルにはハッシュが付きません．

`metrics.csv` は 1 行 1 値の long 形式です．ステップごとの 7 指標は `step` を持ち，run 全体を 1 つの値で表す `converged` (0.0 / 1.0) と `final_iteration` は `scope=run` で `step` を持ちません．条件の表示は [`show-experiment-settings`](visualization.ja.md#show-experiment-settings) を参照．

## sweep（パラメータスイープ）

パラメータの範囲を `start:stop:step` 形式で指定し，グリッドサーチを実行します（sweep は `ratio` ルール専用）．

```bash
# τ を 0.1〜0.9 まで 0.1 刻みでスイープ
cargo run --release -- sweep --threshold 0.1:0.9:0.1

# τ と空き地率の2次元スイープ
cargo run --release -- sweep --threshold 0.1:0.5:0.1 --vacant-rate 0.2:0.4:0.1

# 複数シードで統計的安定性を確認
cargo run --release -- sweep --threshold 0.1:0.9:0.1 --seeds 42,123,456

# グリッドサイズを変更してスイープ
cargo run --release -- sweep --threshold 0.1:0.9:0.1 --rows 20 --cols 20
```

**sweep オプション:**

| オプション | デフォルト | 説明 |
|-----------|-----------|------|
| `--threshold` | 0.333 | τ の範囲（`start:stop:step`）または単一値 |
| `--vacant-rate` | 0.30 | 空き地率の範囲（`start:stop:step`）または単一値 |
| `--rows` | 13 | グリッド行数 |
| `--cols` | 16 | グリッド列数 |
| `--seeds` | 42 | カンマ区切りの乱数シード |
| `--max-iterations` | 500 | 最大反復回数 |
| `--snapshot-interval` | 0 | スナップショット保存間隔（0=保存しない） |
| `--output-dir` | `results` | 出力先ベースディレクトリ |

**出力ファイル:**

sweep は「親 run 1 本 + 条件ごとの子 run」として記録されます．子は親の下ではなく experiment ディレクトリの兄弟として並び，`lineage.parent_run_uid` で親を指します．1 行 1 条件のサマリ CSV は書きません（同じ値は各子 run の `metrics.csv` にあります）．

```
results/
└── schelling/
    ├── sweep_20260405_160827_48d033b7_ee20/   ← 親．parameters がグリッド定義
    │   ├── run.json                            ← lineage.sweep_id を持つ．rng.master_seed は null
    │   └── config.json
    ├── run_20260405_160828_174916dd_955d/     ← 子．lineage.parent_run_uid = 親の run_uid
    │   ├── metrics.csv
    │   └── artifacts/snapshots/
    └── ...
```

親のパスは `runvault path --experiment schelling --latest --subcommand sweep` で取れます．`schelling-tools visualize-sweep` はこの親を受け取り，子 run を集めて従来のサマリ表を組み直します．

## 解析モデル — 境界近隣モデル (BNM) とティッピングモデル

論文 §3–§4 の解析モデル．状態を集計人口 $(W, B)$ に縮約し，許容限界スケジュールから反応曲線を導出して位相平面で動学を解析します．空間配置は扱いません．

### bnm / bnm-basin（境界近隣モデル）

```bash
# 境界近隣モデルの単発実行 (位相図 + 軌跡)
cargo run --release -- bnm --preset fig18 --init 50,25
cargo run --release -- bnm --preset fig19 --init 50,50   # 安定混合 (80, 80) へ収束

# 吸引域解析: 初期条件グリッドを掃いて basin マップを生成
cargo run --release -- bnm-basin --preset fig19 --init-grid 30x30
```

### tipping（ティッピングモデル）

```bash
# ティッピングモデル (投機・非対称・チャネリング込み)
cargo run --release -- tipping --preset fig31 --init 100,15
cargo run --release -- tipping --preset fig30a --speculation linear:alpha=0.3
cargo run --release -- tipping --preset fig31 --asymmetry "w_in=0.5:w_out=2.0:b_in=1.0:b_out=1.0"
```

### プリセット

| キー | 図 | 構造 | 期待される平衡 |
|---|---|---|---|
| `fig18` | Fig. 18 | 直線型 R_max=2，1:2 比 (100:50) | 端点2安定 + 不安定混合 |
| `fig19` | Fig. 19 | 直線型 R_max=5，等数 (100:100) | 端点2 + (80, 80) に安定混合 |
| `fig20` | Fig. 20 | Fig. 19 の分布で人数 2:1 (100:50) | 安定な混合なし（(10.70, 47.76) 付近に不安定な交点が 1 つ） |
| `fig21` | Fig. 21 | 直線型 R_max=2，等数 (100:100) | 混合点 (50, 50) は不安定 |
| `fig22` | Fig. 22 | Fig. 20 で W を最も寛容な 40 人に制限（W: `piecewise:pop_max=100:points=0/60,3/60,5/100`） | (40, 40) 付近に安定混合 |
| `quota_b30` | — (original) | 入域上限 B pop_max=30 | 論文の図ではない |
| `asymmetric_tolerance` | — (original) | 非対称許容 (W R_max=2, B R_max=1) | 論文の図ではない |
| `zero_tolerance_intercept` | — (original) | ゼロ許容者切片付きアフィン (intercept=10, slope=30) | 論文の図ではない |
| `capacity_120` | — (original) | 容量制約 C=120 | 論文の図ではない |
| `s_shaped_cdf` | — (original) | 区分線形 (S字CDF) | 論文の図ではない |
| `tolerant_minority` | — (original) | 不等数 + 少数派が寛容 (B R_max=4) | 論文の図ではない |
| `quota_b20` | — (original) | 強いクオータ (B pop_max=20) | 論文の図ではない |
| `fig30a` | Fig. 30a | B が極めて寛容 | in-tipping のみ |
| `fig30b` | Fig. 30b | Fig.18 と同構造 | out-tipping のみ |
| `fig31` | Fig. 31 | W 不寛容 + B 寛容 | 両ティッピング (典型ホワイトフライト) |
| `fig32` | Fig. 32 | アフィン intercept=20, slope=20 | ティッピングなし |

「— (original)」のプリセットは本再現の独自設定であり，論文の図ではありません．以前の版では `fig23`〜`fig29` と名付けていましたが，旧名はもう使えません．

### スケジュール手動指定

```bash
# 直線型: F(R) = (R/r_max)*pop_max
cargo run --release -- bnm \
  --w-tolerance "linear:r_max=2.0:pop_max=100" \
  --b-tolerance "linear:r_max=2.0:pop_max=50" \
  --init 50,25

# アフィン型: F(R) = clamp(intercept_pop + slope*R, 0, pop_max)
cargo run --release -- bnm \
  --w-tolerance "affine:intercept_pop=20:slope=20:pop_max=100" \
  --b-tolerance "affine:intercept_pop=20:slope=20:pop_max=100" \
  --init 60,60

# 区分線形: points=R/F,R/F,...（R は狭義単調増加．F は点の間を線形補間し，
# 最初の点より左は F(R_0)，最後の点より右は F(R_n)）
# Fig. 22: W のうち 60 人が許容限界 0，残り 40 人が [3, 5] に一様
cargo run --release -- bnm \
  --w-tolerance "piecewise:pop_max=100:points=0/60,3/60,5/100" \
  --b-tolerance "linear:r_max=5:pop_max=50" \
  --init 30,30
```

### 出力ファイル (BNM)

```
results/{timestamp}_bnm/
├── config.json                  # phase / dynamics / init / preset
├── tolerance_w.csv              # CDF F_W(R)
├── tolerance_b.csv
├── reaction_curve_w.csv         # (W, B_W(W))
├── reaction_curve_b.csv         # (B, W_B(B))
├── equilibria.csv               # (w, b, kind, stability)
├── vector_field.csv             # (w, b, dw_sign, db_sign, region)
└── trajectory.csv               # (t, w, b)
```

吸引域解析時は `basin.csv` が，ティッピング時は `tipping_classification.json` が追加されます．

### 可視化

```bash
# BNM (反応曲線・位相図・軌跡・吸引域)
uv run schelling-tools visualize-bnm

# Tipping (上記 + ティッピング類型注釈)
uv run schelling-tools visualize-tipping
```

詳細と出力の解釈は [可視化](visualization.ja.md) を参照してください．
