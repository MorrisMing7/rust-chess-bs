use std::collections::HashMap;

use crate::chess_board::{Board, Square};

pub trait Choise {}
pub trait GameState {
    fn whose_turn() -> bool;
    fn eval() -> u32;
    fn possible_choise() -> Vec<Box<dyn Choise>>;
    fn take_choise(self: &Self, c: impl Choise) -> Self;
}

pub struct ChessGame {
    step: Vec<Board>,
}
impl ChessGame {
    /// 返回一个map 包含形如 A3 的坐标到 棋盘方格的映射 便于页面展示
    pub fn to_view_map(&self) -> HashMap<String, Square> {
        if let Some(b) = self.step.last() {
            b.to_view_map()
        } else {
            panic!("没有")
        }
    }
    pub fn new() -> Self {
        ChessGame { step: vec![Board::new()] }
    }
    /// 移动一个棋子
    /// 并不会校验移动是否合理
    pub fn move_p(&mut self, from_p: String, to_p: String) -> Result<HashMap<String, Square>, String> {
        if from_p.len() != 2 || to_p.len() != 2 {
            return Err("不对".to_string());
        }
        let b = self.step.last().unwrap();
        let from_p = Self::parse_coor(from_p)?;
        let to_p = Self::parse_coor(to_p)?;
        let b = b.move_p(from_p, to_p)?;
        let t = b.to_view_map();
        self.step.push(b);
        return Ok(t);
    }
    /// 转换页面棋子坐标为数组下标
    pub fn parse_coor(h8: String) -> Result<(usize, usize), String> {
        if h8.len() != 2 {
            return Err("无法解析坐标".to_string());
        }
        let (x, y) = h8.split_at(1);
        let x = match x.chars().nth(0) {
            Some(c @ 'A'..='H') => {
                let t = c as usize - b'A' as usize;
                t
            }
            _ => return Err("坐标字母A-H".to_string()),
        };
        let y = match y.parse::<usize>() {
            Ok(c @ 1..=8) => c - 1,
            _ => return Err("坐标数字1-8".to_string()),
        };
        return Ok((x, y));
    }
    /// 查看指定坐标位置的棋子可以走到哪里
    pub fn find_piece_avaible_move(&self, h8: String) -> Result<Vec<String>, String> {
        let p = ChessGame::parse_coor(h8)?;
        let b = self.step.last().unwrap();
        if let Square::Piece { bow, name: _ } = b.get_square(p) {
            if bow != b.get_whose_turn() {
                let t = if bow { "轮到白色" } else { "轮到黑色" };
                return Err(t.to_string());
            }
            let am = b.find_piece_avaible_move(p)?;
            let mut v = Vec::new();
            for (x, y) in am {
                v.push(ChessGame::coor_to_h8(x, y));
            }
            Ok(v)
        } else {
            Err("这里没棋子".to_string())
        }
    }
    /// 数组下标转换为页面坐标
    fn coor_to_h8(x: usize, y: usize) -> String {
        let mut h8 = String::new();
        h8.push(('A' as u8 + x as u8) as char);
        h8.push_str((y + 1).to_string().as_str());
        h8
    }

    /// 兵升变
    pub fn pawn_promote(&mut self, name: char) -> Result<HashMap<String, Square>, String> {
        let b = self.step.last().unwrap();
        let t = b.pawn_promote(name)?;
        let tt = t.to_view_map();
        self.step.push(t);
        Ok(tt)
    }
}
