# セットアップ
cargo install svd2rust
cargo install form
cargo install svdtools

powershell -ExecutionPolicy Bypass -File .\patch.ps1
svdtools patch nrf54l15_patch.yaml patched.svd
svd2rust -i patched.svd --target cortex-m

cargo init --lib
form -i .\lib.rs -o .\src\
```powershell
Remove-Item .\lib.rs
```
Cargo.tomlを以下にする
```toml
[package]
name = "nrf54l15-pac"
version = "0.1.0"
edition = "2021"

[dependencies]
# svd2rustが生成したコードが内部で要求する必須クレート群
cortex-m = "0.7.7"
vcell = "0.1.3"
critical-section = "1.1.3"

# 割り込み機能（device.x や #[interrupt] など）を有効にするためのオプション設定
[features]
default = ["rt"]
rt = ["cortex-m/critical-section-single-core"]

[lib]
# 参照先をルートから、formが生成した src/lib.rs へ正しく修正
path = "src/lib.rs"
```
cargo fmt
cargo check

# コメント
- read-writeonce ➡  read-write （前回のパースエラー回避）
- GLOBAL_ ➡  （空文字に置換して削除）
    - これにより、生成されるPACが dp.GLOBAL_P0 から dp.P0 になり、マニュアルと一致して劇的に使いやすくなります。
- 以下をCLOCK_NSとPOWER_NSとCLOCK_SとPOWER_Sに追加
    ```xml
    <interrupt>
        <name>CLOCK_POWER</name>
        <value>261</value>
    </interrupt>
    ```
- VPR（RISC-Vサブコア）の配列数バグ修正: ハードウェアの仕様上は23個あるタスク/イベントレジスタ（TASKS_TRIGGER[23]）が、SVD内ではなぜか dim=7（7個）と過小評価されているのを、正しい 0x17（23個）に修正
- svdtools（YAML）で配列化だけを定義する
    - GPIO (P0, P1...) の pin_cnf*
    - TIMER / GRTC / RTC の cc* (Capture/Compareレジスタ)
    - WDT (ウォッチドッグ) の rr* (Reloadレジスタ)
    - PWM の seq* (Sequence設定群)