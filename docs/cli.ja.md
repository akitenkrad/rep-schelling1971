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
| `--metric` | `chebyshev` | 移動先を並べる距離: `chebyshev` / `manhattan` |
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

どのエージェントが動くかを切り替えます．論文の規則は `standard` で，`strict` は本実装で足した運用です．

| モード | 意味 | 対応論文図 |
|---|---|---|
| `standard` | 緩運用: 不満足なエージェントのみ移動（デフォルト） | Fig. 9–14 |
| `strict` | 本実装の拡張: 不満足者に加えて，満足しているエージェントも同色比率を厳密に改善できる空きセルへ投機的に移動する | なし（論文の Fig. 8 は処理順の違いで，この運用ではない） |

```bash
# strict 運用: 緩運用よりはるかに鋭い分離が起こる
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

### 移動距離 (`--metric`)

`--metric` は移動先候補を並べる距離を切り替えます．既定の `chebyshev` は従来の結果を維持します．感度確認には `manhattan` を指定できます．どちらの距離でも，同距離のセルは行優先順を維持します．

```bash
# 移動先候補をマンハッタン距離で並べる
cargo run --release -- run --threshold 0.5 --metric manhattan
```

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

# 全条件でマンハッタン距離を使う
cargo run --release -- sweep --threshold 0.1:0.9:0.1 --metric manhattan
```

**sweep オプション:**

| オプション | デフォルト | 説明 |
|-----------|-----------|------|
| `--threshold` | 0.333 | τ の範囲（`start:stop:step`）または単一値 |
| `--vacant-rate` | 0.30 | 空き地率の範囲（`start:stop:step`）または単一値 |
| `--rows` | 13 | グリッド行数 |
| `--cols` | 16 | グリッド列数 |
| `--seeds` | 42 | カンマ区切りの乱数シード |
| `--metric` | `chebyshev` | 移動先を並べる距離: `chebyshev` / `manhattan` |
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
# 戸数 C のエリアでのティッピング (容量線 W + B = C)
cargo run --release -- tipping --preset fig30_upper                 # 住み替え 0.02 (プリセットの既定値)
cargo run --release -- tipping --preset fig30_lower --init 85,15    # in-tipping 点を越えた初期値
cargo run --release -- tipping --preset fig32 --turnover 0.02       # 住み替え率をプリセットより優先
cargo run --release -- tipping --preset fig31_middle --capacity 120 # 戸数をプリセットより優先

# 拡張 (投機・非対称・チャネリング) も同じ容量・住み替えの処理を使う
cargo run --release -- tipping --preset fig30_upper --speculation linear:alpha=0.3
cargo run --release -- tipping --preset fig31_middle --asymmetry "w_in=0.5:w_out=2.0:b_in=1.0:b_out=1.0"
```

ティッピングモデルは，境界近隣モデルを住宅の戸数 $C$ が決まったエリアに当てはめたものです（論文 pp.181–186）．

- `--capacity <C>`：戸数（プリセットより優先）．容量がまったく無い場合，動学は制約なしで，容量線の解析は $C = W_{\max}$ を使います．`--channeling c`（0〜1）は実効容量を $C \times c$ に縮め，解析と終状態もこの実効容量で行います．
- `--turnover <τ>`：構成とは無関係な理由で単位時間あたりに転出する住民の割合．既定はプリセットの値（`fig30_upper` / `fig30_lower` は 0.02，それ以外は 0）．`bnm` も `--turnover` を受け付けます（既定 0）．

動学の 1 ステップ（連続モデル，刻み $dt$）：各集団の目標 $a$ は，満足集合のうち現在の人数を含む連結区間の上端（満足していなければ，それより下で満足する最大の人数）です．$dW = k_W(a_W - W)$ として，

- **退出**（容量に関係なく実行）：$e_W = (\max(0, -dW) + \tau W)\,dt$
- **流入の希望**：$D_W = (\max(0, dW) + \tau W\,[dW \ge 0])\,dt$．まだ入りたい集団は転出者の分を補充します．
- **容量**：$D_W + D_B$ が空き $\max(0, C - W_1 - B_1)$ を超えれば，両方の流入を同じ比率で縮めます．既存の住民は縮めません．

容量なし・$\tau = 0$ なら，境界近隣モデルの 1 ステップと変わりません．

容量線の解析は，点 $(C - b, b)$，$b \in (0, C]$（$W \le W_{\max}$，$b \le B_{\max}$ の範囲）を走査します．W が満足するのは $b \le B_W(C - b)$，B が満足するのは $C - b \le W_B(\max(b, 1))$ のときです（1 人目の B は $b = 1$ で判定）．出力は次のとおりです．

| 項目 | 意味 |
|---|---|
| `white_content_segments` / `black_content_segments` | 容量線上で W / B が満足する $b$ の区間 |
| `in_tipping_point` | B が満足する最初の区間の始点（B の反応曲線が容量線を切る点，p.183） |
| `encloses_all_white` | `in_tipping_point <= 1`．1 人目の B から入ってくる（B の反応曲線が「右下の点を囲む」） |
| `out_tipping_point` | W が満足しない最初の区間の始点（W の反応曲線が容量線を下回る点） |
| `evacuation_stops` | out-tipping 点より後ろにある W の満足区間．W の退出が止まる水準（Fig. 32） |
| `minority_fills_capacity` | $B_{\max} \ge C$．B だけでエリアを埋められる（Fig. 30 と Fig. 31 の違い） |

軌道の終状態は `all_white` / `all_black` / `mixed` / `empty`（0.5 人未満は 0 人とみなす）で，`vacant` $= C - W - B$ と `full`（`vacant < 0.5`）を併せて出します．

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
| `fig30_upper` | Fig. 30（上段） | C=100；W 直線型 R_max=2；B `piecewise:pop_max=100:points=0/0,2/60,10/90,200/100`；住み替え 0.02；初期値 (100, 0) | 1 人目の B から満足；全 B・満室で終わる |
| `fig30_lower` | Fig. 30（下段） | C=100；W 直線型 R_max=2；B 直線型 R_max=8；住み替え 0.02；初期値 (100, 0) | in-tipping 点 b=12.5；全 W のまま（(85, 15) からは全 B） |
| `fig31_middle` | Fig. 31（中段） | C=100；W 直線型 R_max=1；B 直線型 R_max=8，50 人；初期値 (80, 20) | B の満足区間 b∈[15.25, 41.0]；全 B・空き 50 で終わる |
| `fig31_lower` | Fig. 31（下段） | C=100；W 直線型 R_max=1；B `piecewise:pop_max=20:points=5/0,10/20`；初期値 (85, 15) | (72.4, 20.0) 付近で混合・空き 7.6 |
| `fig32` | Fig. 32 | C=100；W `piecewise:pop_max=100:points=0/20,0.5/20,0.6/80,2/100`；B は `fig30_upper` と同じ；初期値 (97, 3) | W の退出が b∈[20, 34.35] で止まる；(80, 20) で混合・満室（`--turnover 0.02` なら全 B） |

「— (original)」のプリセットは本再現の独自設定であり，論文の図ではありません．以前の版では `fig23`〜`fig29` と名付けていましたが，旧名はもう使えません．

論文は Fig. 30〜32 に数値を示していません．5 つのティッピング用プリセットは，各パネルの説明に合うように作った分布であり，論文から読み取った値ではありません．以前の `fig30a` / `fig30b` / `fig31`（容量なし）と，その 4 類型（`in_tipping_only` / `out_tipping_only` / `both` / `neither`．論文に無い分類）は削除しました．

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

吸引域解析時は `basin.csv` が追加されます．ティッピング時は `capacity_line.csv`（列 `b, w, white_content, black_content`）と `tipping_analysis.json`（`capacity_line`：容量線の解析，`end_state`：`kind`，`w`，`b`，`vacant`，`full`）が追加されます．以前の `tipping_classification.json` は出力しません．

### 可視化

```bash
# BNM (反応曲線・位相図・軌跡・吸引域)
uv run schelling-tools visualize-bnm

# Tipping: 位相平面 1 枚 (容量線・満足区間・ティッピング点・軌道)
uv run schelling-tools visualize-tipping <run dir>
```

詳細と出力の解釈は [可視化](visualization.ja.md) を参照してください．
