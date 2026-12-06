[English](reproduction.md) | **日本語**

# 論文再現実験（Fig. 7–32）

`schelling-tools reproduce` は論文で報告された主要実験を一括で実行し，各図の報告値との比較レポートを生成します．

```bash
# 全実験を5シードで再現（推奨）
uv run schelling-tools reproduce

# シード指定
uv run schelling-tools reproduce --seeds 42,123,456,789,2024

# 特定実験のみ実行（カンマ区切り可）
uv run schelling-tools reproduce --only fig11_tau_one_third,fig16_congregationist_min_same_3

# τ感度解析をスキップして高速化
uv run schelling-tools reproduce --skip-sweep

# 解析モデル (Fig.18-32) をスキップ
uv run schelling-tools reproduce --skip-analytic

# 解析モデルのみ実行 (空間モデル + τ感度解析をスキップ)
uv run schelling-tools reproduce --analytic-only

# cargo build をスキップ（ビルド済みバイナリを使う）
uv run schelling-tools reproduce --skip-build
```

## 再現対象

| キー | 図 | 設定 | 論文値 |
|---|---|---|---|
| `fig11_tau_one_third` | Fig. 11 | τ=1/3, 等数 | avg_same 65–75% |
| `fig09_tau_one_half_lenient` | Fig. 9 | τ=1/2, 等数（緩運用） | avg_same 80–83% |
| `fig08_tau_one_half_strict` | Fig. 8 | τ=1/2, 等数, `--move-mode strict`（論文の手順とは異なる．注記を参照） | 自分を含めた同色比率 89–91% |
| `fig12_unequal_two_to_one` | Fig. 12 | τ=1/3, 不等数 97:49, `best-local` 戦略 | 少数派 >80% |
| `fig16_congregationist_min_same_3` | Fig. 16 | `min-same:3` | avg_same ≈75%, 異色近隣なし ≈38% |
| `fig17_integrationist_bounded_3_6` | Fig. 17 | `bounded:3:6` | 定性報告: dead space形成・収束困難 |
| `fig14_tau_sweep` | Fig. 14 | τ=0.10–0.60 (0.05刻み) | 0.35–0.50で急峻な上昇 |

## 解析モデル (BNM + Tipping)

| キー | 図 | 設定 | 期待される結果 |
|---|---|---|---|
| `fig18_linear_two_to_one` | Fig. 18 | 直線型・1:2 比 | 端点2安定 + 不安定混合 |
| `fig19_linear_rmax5_equal` | Fig. 19 | 直線型 R_max=5，等数 (100:100) | (80, 80) に安定混合，そこへ収束 |
| `fig20_linear_rmax5_two_to_one` | Fig. 20 | Fig. 19 の分布で人数 2:1 (100:50) | 安定な混合なし（(10.70, 47.76) 付近に不安定な交点が 1 つ） |
| `fig21_linear_rmax2_equal` | Fig. 21 | 直線型 R_max=2，等数 (100:100) | 混合点 (50, 50) は不安定 |
| `fig22_limit_a_to_40_most_tolerant` | Fig. 22 | Fig. 20 で W を最も寛容な 40 人に制限（残り 60 人は許容限界 0） | (40, 40) 付近に安定混合，そこへ収束 |
| `quota_b30` | — (original) | 入域上限 B pop_max=30 | 論文の図ではない |
| `asymmetric_tolerance` | — (original) | 非対称許容 (W R_max=2, B R_max=1) | 論文の図ではない |
| `zero_tolerance_intercept` | — (original) | ゼロ許容者切片付きアフィン (intercept=10, slope=30) | 論文の図ではない |
| `capacity_120` | — (original) | 容量制約 C=120 | 論文の図ではない |
| `s_shaped_cdf` | — (original) | 区分線形 (S字CDF) | 論文の図ではない |
| `tolerant_minority` | — (original) | 不等数 + 少数派が寛容 (B R_max=4) | 論文の図ではない |
| `quota_b20` | — (original) | 強いクオータ (B pop_max=20) | 論文の図ではない |
| `fig30_upper` | Fig. 30（上段） | C=100；W 直線型 R_max=2；B は寛容な裾を持つ分布（R は 200 まで）；住み替え 0.02 | B の反応曲線が満室の全 W の点を囲む（1 人目の B から入る）；全 B・満室で終わる |
| `fig30_lower` | Fig. 30（下段） | C=100；W 直線型 R_max=2；B 直線型 R_max=8；住み替え 0.02 | in-tipping 点 b=12.5；(100, 0) からは全 W・満室のまま |
| `fig31_middle` | Fig. 31（中段） | C=100；W 直線型 R_max=1；B 50 人・直線型 R_max=8 | 容量線上に W の満足区間なし；全 B・空き 50 で終わる |
| `fig31_lower` | Fig. 31（下段） | C=100；W 直線型 R_max=1；B 20 人（5:1 未満は受け入れない） | (72.4, 20.0) 付近で混合・空き 7.6 で終わる |
| `fig32` | Fig. 32 | C=100；W に許容限界 0 の 20 人（多峰の反応曲線）；B は `fig30_upper` と同じ | W の退出が b∈[20, 34.35] で止まる；(80, 20) で混合・満室 |

「— (original)」の行は本再現の独自設定であり，論文の図ではありません．以前の版では `fig23`〜`fig29` と名付けていましたが，論文の同じ番号の図とは条件が異なるため改名しました．旧名はもう使えません．

### ティッピング（Fig. 30〜32）

論文のティッピングの節（pp.181–186）は，境界近隣モデルを住宅の戸数 $C$ が決まったエリアに当てはめたもので，Fig. 30〜32 はすべて容量線 $W + B = C$ と 2 本の反応曲線の位置関係で議論されています．**論文はこれらの図に数値を示していない**ため，5 つのティッピング用プリセットは各パネルの説明に合うように作った分布です（いずれも $C = 100$）．論文から読み取った値ではありません．

ティッピングの実験は，容量線上の量を `tipping_analysis.json` で照合します．

- in-tipping 点があるか（容量線上で B が満足する最初の区間の始点．B の反応曲線が容量線を切る点）
- それが $b \le 1$ か（`encloses_all_white`．1 人目の B から入ってくる）
- 軌道の終状態：`all_white` / `all_black` / `mixed` / `empty`，満室かどうか，空き戸数（±0.5）

以前の 4 類型（`in_tipping_only` / `out_tipping_only` / `both` / `neither`）と，プリセット `fig30a` / `fig30b` / `fig31` は削除しました．この分類は論文に無く，旧プリセットには容量がありませんでした．

## 注記

- **Fig. 8** は，論文では Fig. 9 と同じ規則・同じ初期配置で，**動かす順序だけを変えた**均衡です（Fig. 8 は左上から，Fig. 9 は中央から外側へ．論文 p.156）．満足したエージェントも動く運用は論文にありません．プリセット `fig08_tau_one_half_strict` は本実装で足した `--move-mode strict` で動かすので，論文の Fig. 8 の再現ではなく，分離がどこまで進むかを見る参考の実験です（τ=1/2 ではほぼ完全分離に達します）．また論文の 89–91% は自分自身を近傍に含めて数えた値で（p.158），`avg_same` とは定義が違うため，直接は比べられません．
- **Fig. 22（人数の制限）**: 最も寛容な 40 人の W だけを入れることは，残りの 60 人を許容限界 0 として扱うのと同じです（論文 p.174）．そのため W の分布は `piecewise:pop_max=100:points=0/60,3/60,5/100` とし，60 人が R=0，入れる 40 人が R∈[3, 5] に一様に分布します．W の反応曲線は W=40 で垂直に落ち，安定混合はその垂直部分の上にあります．
- **Fig. 12（不等数）** は `--move-strategy best-local` で実行し，少数派が最も同質な区画へ寄り集まります．これにより少数派クラスタ比率が論文値 > 80% に近づきます（`nearest` 戦略のおよそ 55–67% に対して）．
- **Fig. 17 は論文が定量値を示していない**ため，数値比較ではなく収束ステップ数の挙動（統合選好は収束困難）で論文挙動を確認します．

## 出力ファイル

```
results/paper_reproduction/{timestamp}/
├── reproduction_summary.json       ← 構造化データ（per-seed メトリクスと集計）
├── reproduction_summary.csv        ← 表形式の per-seed 結果
├── reproduction_report.txt         ← コンソール出力と同じ比較レポート
├── fig11_tau_one_third/
│   └── seed_{N}/schelling/run_{timestamp}_{cfg8}_{exec4}/metrics.csv
├── fig16_congregationist_min_same_3/
│   └── ...
├── fig14_tau_sweep/
│   └── schelling/
│       ├── sweep_{timestamp}_{cfg8}_{exec4}/   ← 親（グリッド定義）
│       └── run_{timestamp}_{cfg8}_{exec4}/     ← 条件ごとの子
└── fig18_bnm_linear/
    └── schelling-analytic/bnm_{timestamp}_{cfg8}_{exec4}/artifacts/
```

各実験の出力は runvault の run ディレクトリになり，`reproduce` はその場所を `runvault path --latest --subcommand ...` で解決します．τ 感度解析（Fig. 14）のサマリ表はファイルとしては存在せず，親 run に紐づく子 run から組み直されます．

結果のメトリクスや図の読み方は [可視化 — 出力の解釈](visualization.ja.md#出力の解釈) を参照してください．
