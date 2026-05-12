// src/main.rs
use alloy_primitives::U256;

/// 最小構成の仮想マシン「Coral」
/// ジェネリクスを排し、EVM標準のU256を直接扱う設計に変更
pub struct EVM {
    pc: usize,        // プログラムカウンタ
    code: Vec<u8>,    // 実行するバイトコード
    stack: Vec<U256>, // スタック（直接U256を使用）
}

impl EVM {
    // codeの所有権をEVMに渡し、外部からの予期せぬ変更を防ぐ
    pub fn new(code: Vec<u8>) -> Self {
        Self {
            pc: 0,
            code,
            // スタックの最大容量1024をあらかじめ確保
            stack: Vec::with_capacity(1024),
        }
    }

    /// スタックに値を積む
    pub fn push(&mut self, val: U256) -> Result<(), &'static str> {
        if self.stack.len() >= 1024 {
            return Err("Stack overflow: 1024要素を超えています");
        }
        self.stack.push(val);
        Ok(())
    }
    
    /// スタックから値を取り出す
    pub fn pop(&mut self) -> Result<U256, &'static str> {
        self.stack.pop().ok_or("Stack underflow")
    }

    /// 仮想マシンのメインループ
    pub fn run(&mut self) -> Result<(), &'static str> {
        while self.pc < self.code.len() {
            let opcode = self.code[self.pc];

            match opcode {
                0x00 => {
                    // STOP: 正常終了
                    return Ok(());
                }
                0x01 => {
                    // ADD: スタックから2つ値を取り出し、加算して戻す
                    let val1 = self.pop()?;
                    let val2 = self.pop()?;
                    // U256同士の加算（オーバーフロー時はラップする仕様）
                    self.push(val1 + val2)?;
                    self.pc += 1;
                }
                0x60 => {
                    // PUSH1: 次の1バイトを読み取ってU256としてスタックに積む
                    // pc + 1 が範囲内かチェック（簡易的な実装）
                    if self.pc + 1 >= self.code.len() {
                        return Err("Unexpected end of code for PUSH1");
                    }
                    let val = self.code[self.pc + 1];
                    self.push(U256::from(val))?;
                    self.pc += 2;
                }
                _ => return Err("未定義の命令（Unknown Opcode）"),
            }
        }
        Ok(())
    }
}

fn main() {
    // "3 + 5" を計算して停止するバイトコード
    let code = vec![0x60, 0x03, 0x60, 0x05, 0x01, 0x00];
    
    // 型引数なしでインスタンス化できるためスッキリします
    let mut coral = EVM::new(code);
    
    println!("Coral EVM 実行開始...");

    if let Err(e) = coral.run() {
        println!("実行エラー: {}", e);
        return;
    }
    
    // 結果の確認
    match coral.pop() {
        Ok(res) => println!("計算結果: {}", res),
        Err(e) => println!("エラー: {}", e),
    }
}
