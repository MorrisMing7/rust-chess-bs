use std::collections::HashMap;

use serde::Serialize;

#[derive(Clone, Copy, Serialize)]
#[serde(untagged)]
pub enum Square {
    None,
    Piece { name: char, bow: bool },
}

#[derive(Serialize)]
pub struct Board {
    board: [[Square; 8]; 8],
    whose_turn: bool,
    /// 过路兵
    en_passant: Option<(usize, usize)>,
    /// 黑/白色方的A/H侧的rook移动过
    rook_moved_bow_aoh: [[bool; 2]; 2],
    /// 黑/白方k是否移动过
    king_moved: [bool; 2],
    /// 等待升变的兵
    pub pawn_promote: Option<(usize, usize)>,
}

impl Board {
    pub fn get_square(&self, p: (usize, usize)) -> Square {
        self.board[p.0][p.1]
    }
    pub fn get_whose_turn(&self) -> bool {
        self.whose_turn
    }
    pub fn new() -> Self {
        let mut board: [[Square; 8]; 8] = [[Square::None; 8]; 8];
        for i in 0..8 {
            board[i][0] = Square::Piece { name: PIECE_ORDER[i], bow: false };
            board[i][1] = Square::Piece { name: PIECE_P, bow: false };
            board[i][6] = Square::Piece { name: PIECE_P, bow: true };
            board[i][7] = Square::Piece { name: PIECE_ORDER[i], bow: true };
        }
        Board {
            board,
            whose_turn: false,
            en_passant: None,
            rook_moved_bow_aoh: [[false; 2]; 2],
            king_moved: [false; 2],
            pawn_promote: None,
        }
    }

    pub fn to_view_map(&self) -> HashMap<String, Square> {
        let mut map = HashMap::new();
        for i in 0..8 {
            for j in 0..8 {
                if let Square::Piece { name, bow } = self.board[i][j] {
                    let mut id = String::new();
                    id.push(('A' as u8 + i as u8) as char);
                    id.push_str((j + 1).to_string().as_str());
                    map.insert(id, Square::Piece { name, bow });
                }
            }
        }

        if let Some(_) = self.pawn_promote {
            map.insert("pawnPromote".to_string(), Square::Piece { name: 'H', bow: true });
        }
        map
    }

    pub fn move_p(&self, from_p: (usize, usize), to_p: (usize, usize)) -> Result<Self, String> {
        if let Some(_) = self.pawn_promote {
            return Err("兵等待升变".to_string());
        }
        let mut b = Board {
            board: self.board.clone(),
            whose_turn: !self.whose_turn,
            en_passant: None,
            rook_moved_bow_aoh: self.rook_moved_bow_aoh,
            king_moved: self.king_moved,
            pawn_promote: None,
        };
        match self.board[from_p.0][from_p.1] {
            Square::Piece { name: PIECE_P, bow } => {
                //记录过路兵
                if from_p.1 + 2 == to_p.1 || to_p.1 + 2 == from_p.1 {
                    b.en_passant = Some(to_p);
                }
                //吃过路兵
                else if let Some((epx, epy)) = self.en_passant {
                    if (from_p.0 + 1 == epx || from_p.0 == epx + 1) && ((!bow && to_p.1 == 5) || (bow && to_p.1 == 2)) {
                        b.board[epx][epy] = Square::None;
                    }
                }
                //升变
                match (to_p.1, bow) {
                    (0, true) | (7, false) => b.pawn_promote = Some(to_p),
                    _ => (),
                }
            }
            //记录rook的移动
            Square::Piece { name: PIECE_R, bow } => {
                if from_p.0 == 0 || from_p.0 == 7 {
                    let aoh = if from_p.0 == 0 { 0 } else { 1 };
                    let bow = if bow { 0 } else { 1 };
                    b.rook_moved_bow_aoh[bow][aoh] = true;
                }
            }
            //记录king的移动
            Square::Piece { name: PIECE_K, bow } => {
                let bow = if bow { 0 } else { 1 };
                b.king_moved[bow] = true;
                // 王车易位
                if to_p.0 > from_p.0 + 1 || from_p.0 > to_p.0 + 1 {
                    // a/h侧
                    let aoh = if to_p.0 == 1 { 0 } else { 1 };
                    // rook的移动
                    let (rook_from_x, rook_to_x) = if to_p.0 == 1 { (0, 2) } else { (7, 5) };
                    b.board[rook_to_x][from_p.1] = b.board[rook_from_x][from_p.1];
                    b.board[rook_from_x][from_p.1] = Square::None;
                    b.rook_moved_bow_aoh[bow][aoh] = true;
                }
            }
            _ => (),
        }

        b.board[to_p.0][to_p.1] = b.board[from_p.0][from_p.1];
        b.board[from_p.0][from_p.1] = Square::None;
        return Ok(b);
    }

    pub fn pawn_promote(&self, promote_name: char) -> Result<Self, String> {
        match promote_name {
            PIECE_R | PIECE_N | PIECE_B | PIECE_Q => {}
            _ => {
                return Err("输入字符应为具体棋子".to_string());
            }
        }
        let mut b = Board {
            board: self.board.clone(),
            whose_turn: !self.whose_turn,
            en_passant: None,
            rook_moved_bow_aoh: self.rook_moved_bow_aoh,
            king_moved: self.king_moved,
            pawn_promote: self.pawn_promote,
        };
        if let Some((x, y)) = self.pawn_promote {
            if let Square::Piece { name: p_name, bow } = b.board[x][y] {
                if p_name == PIECE_P {
                    b.board[x][y] = Square::Piece { name: promote_name, bow };
                }
            }
        }
        Ok(b)
    }

    pub fn find_piece_avaible_move(&self, p: (usize, usize)) -> Result<Vec<(usize, usize)>, String> {
        let x = p.0;
        let y = p.1;
        match self.board[x][y] {
            Square::None => panic!(),
            Square::Piece { name: PIECE_K, bow } => self.check_move_k(x as i8, y as i8, bow),
            Square::Piece { name: PIECE_Q, bow } => self.check_move_q(x as i8, y as i8, bow),
            Square::Piece { name: PIECE_R, bow } => self.check_move_r(x as i8, y as i8, bow),
            Square::Piece { name: PIECE_B, bow } => self.check_move_b(x as i8, y as i8, bow),
            Square::Piece { name: PIECE_N, bow } => self.check_move_n(x as i8, y as i8, bow),
            Square::Piece { name: PIECE_P, bow } => self.check_move_p(x as i8, y as i8, bow),

            _ => panic!("shenmegui"),
        }
    }

    fn check_move_r(&self, x: i8, y: i8, self_color: bool) -> Result<Vec<(usize, usize)>, String> {
        let mut v = Vec::new();
        v.append(&mut self.check_move(x, y, 1, 0, self_color, true));
        v.append(&mut self.check_move(x, y, 0, 1, self_color, true));
        v.append(&mut self.check_move(x, y, -1, 0, self_color, true));
        v.append(&mut self.check_move(x, y, 0, -1, self_color, true));
        Ok(v)
    }
    fn check_move_b(&self, x: i8, y: i8, self_color: bool) -> Result<Vec<(usize, usize)>, String> {
        let mut v = Vec::new();
        v.append(&mut self.check_move(x, y, 1, 1, self_color, true));
        v.append(&mut self.check_move(x, y, 1, -1, self_color, true));
        v.append(&mut self.check_move(x, y, -1, 1, self_color, true));
        v.append(&mut self.check_move(x, y, -1, -1, self_color, true));
        Ok(v)
    }
    fn check_move_q(&self, x: i8, y: i8, self_color: bool) -> Result<Vec<(usize, usize)>, String> {
        let mut v = Vec::new();
        v.append(&mut self.check_move_r(x, y, self_color)?);
        v.append(&mut self.check_move_b(x, y, self_color)?);
        Ok(v)
    }
    fn check_move_n(&self, x: i8, y: i8, self_color: bool) -> Result<Vec<(usize, usize)>, String> {
        let mut v = Vec::new();
        v.append(&mut self.check_move(x, y, 1, 2, self_color, false));
        v.append(&mut self.check_move(x, y, 1, -2, self_color, false));
        v.append(&mut self.check_move(x, y, -1, 2, self_color, false));
        v.append(&mut self.check_move(x, y, -1, -2, self_color, false));

        v.append(&mut self.check_move(x, y, 2, 1, self_color, false));
        v.append(&mut self.check_move(x, y, -2, 1, self_color, false));
        v.append(&mut self.check_move(x, y, 2, -1, self_color, false));
        v.append(&mut self.check_move(x, y, -2, -1, self_color, false));
        Ok(v)
    }

    fn check_move_p(&self, x: i8, y: i8, bow: bool) -> Result<Vec<(usize, usize)>, String> {
        if (y == 0 && bow) || (y == 7 && !bow) {
            return Err("兵没升变 !!?".to_string());
        }
        let mut v = Vec::new();
        //向前移动
        let forward_y = if bow { y - 1 } else { y + 1 } as usize;
        if let Square::None = self.board[x as usize][forward_y] {
            v.push((x as usize, forward_y));
        }
        //过路兵
        if let Some((epx, epy)) = self.en_passant {
            if y as usize == epy && (x as usize == epx + 1 || x as usize + 1 == epx) {
                v.push((epx, forward_y));
            }
        }
        //两步
        if y == 6 && bow {
            if let (Square::None, Square::None) = (self.board[x as usize][5], self.board[x as usize][4]) {
                v.push((x as usize, 4));
            }
        } else if y == 1 && !bow {
            if let (Square::None, Square::None) = (self.board[x as usize][2], self.board[x as usize][3]) {
                v.push((x as usize, 3));
            }
        }
        //吃
        for tx in [x + 1, x - 1] {
            if tx >= 0 && tx <= 7 {
                let enemy = !bow;
                if let Square::Piece { name: _, bow } = self.board[tx as usize][forward_y as usize] {
                    if bow == enemy {
                        v.push((tx as usize, forward_y as usize));
                    }
                }
            }
        }
        Ok(v)
    }

    fn check_move_k(&self, x: i8, y: i8, self_color: bool) -> Result<Vec<(usize, usize)>, String> {
        let mut v = Vec::new();

        // 王车易位
        let bow = if self_color { 0 } else { 1 };
        // 黑色方在y坐标7
        let ty = if self_color { 7 } else { 0 };
        // a一侧判断
        match (self.king_moved[bow], self.rook_moved_bow_aoh[bow][0], self.board[1][ty], self.board[2][ty]) {
            (false, false, Square::None, Square::None) => {
                if self.check_point_safe_for_king(1, ty as i8, self_color)
                    && self.check_point_safe_for_king(2, ty as i8, self_color)
                {
                    v.push((1, ty));
                }
            }
            _ => (),
        }
        // h一侧判断
        match (
            self.king_moved[bow], self.rook_moved_bow_aoh[bow][1], self.board[4][ty], self.board[5][ty],
            self.board[6][ty],
        ) {
            (false, false, Square::None, Square::None, Square::None) => {
                if self.check_point_safe_for_king(4, ty as i8, self_color)
                    && self.check_point_safe_for_king(5, ty as i8, self_color)
                    && self.check_point_safe_for_king(6, ty as i8, self_color)
                {
                    v.push((6, ty));
                }
            }
            _ => (),
        }

        //周围八个格子是否可以走
        for (tx, ty) in [
            (0, 1),
            (0, -1),
            (1, 0),
            (-1, 0),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            let tx = x + tx;
            let ty = y + ty;
            if tx < 0 || tx > 7 || ty < 0 || ty > 7 {
                continue;
            }
            //有己方棋子，跳过该点
            if let Square::Piece { name: _, bow } = self.board[tx as usize][ty as usize] {
                if bow == self_color {
                    continue;
                }
            }
            let coor_safe = self.check_point_safe_for_king(tx, ty, self_color);
            if coor_safe {
                v.push((tx as usize, ty as usize));
            }
        }
        Ok(v)
    }

    /// 判断 tx,ty 点对 self_color 的 king 来说是否安全
    fn check_point_safe_for_king(&self, tx: i8, ty: i8, self_color: bool) -> bool {
        let mut coor_safe: bool = true
        //B
        && self.check_for_safe(tx, ty, 1, 1, vec![PIECE_B, PIECE_Q], !self_color, true)
        && self.check_for_safe(tx, ty, 1, -1, vec![PIECE_B, PIECE_Q], !self_color, true)
        && self.check_for_safe(tx, ty, -1, 1, vec![PIECE_B, PIECE_Q], !self_color, true)
        && self.check_for_safe(tx, ty, -1, -1, vec![PIECE_B, PIECE_Q], !self_color, true)
        //R
        && self.check_for_safe(tx, ty, 0, 1, vec![PIECE_R, PIECE_Q], !self_color, true)
        && self.check_for_safe(tx, ty, 0, -1, vec![PIECE_R, PIECE_Q], !self_color, true)
        && self.check_for_safe(tx, ty, 1, 0, vec![PIECE_R, PIECE_Q], !self_color, true)
        && self.check_for_safe(tx, ty, -1, 0, vec![PIECE_R, PIECE_Q], !self_color, true)
        //N
        && self.check_for_safe(tx, ty, 2, 1, vec![PIECE_N], !self_color, false)
        && self.check_for_safe(tx, ty, 2, -1, vec![PIECE_N], !self_color, false)
        && self.check_for_safe(tx, ty, -2, 1, vec![PIECE_N], !self_color, false)
        && self.check_for_safe(tx, ty, -2, -1, vec![PIECE_N], !self_color, false)
        && self.check_for_safe(tx, ty, 1, 2, vec![PIECE_N], !self_color, false)
        && self.check_for_safe(tx, ty, 1, -2, vec![PIECE_N], !self_color, false)
        && self.check_for_safe(tx, ty, -1, 2, vec![PIECE_N], !self_color, false)
        && self.check_for_safe(tx, ty, -1, -2, vec![PIECE_N], !self_color, false)
        //K
        && self.check_for_safe(tx, ty, 1, 1, vec![PIECE_K], !self_color, false)
        && self.check_for_safe(tx, ty, 1, -1, vec![PIECE_K], !self_color, false)
        && self.check_for_safe(tx, ty, -1, 1, vec![PIECE_K], !self_color, false)
        && self.check_for_safe(tx, ty, -1, -1, vec![PIECE_K], !self_color, false)
        && self.check_for_safe(tx, ty, 0, 1, vec![PIECE_K], !self_color, false)
        && self.check_for_safe(tx, ty, 0, -1, vec![PIECE_K], !self_color, false)
        && self.check_for_safe(tx, ty, 1, 0, vec![PIECE_K], !self_color, false)
        && self.check_for_safe(tx, ty, -1, 0, vec![PIECE_K], !self_color, false);
        //check pawn
        let danger_pawn_y = if self_color { ty - 1 } else { ty + 1 };
        if danger_pawn_y >= 0 || danger_pawn_y <= 7 {
            for dx in [1, -1] {
                let tx = tx + dx;
                if tx < 0 || tx > 7 {
                    continue;
                }
                if let Square::Piece { name, bow } = self.board[tx as usize][danger_pawn_y as usize] {
                    if name == PIECE_P && bow == !self_color {
                        coor_safe = false;
                    }
                }
            }
        }
        return coor_safe;
    }

    fn check_move(&self, x: i8, y: i8, dx: i8, dy: i8, self_color: bool, recurive: bool) -> Vec<(usize, usize)> {
        let mut t = Vec::new();
        let x = dx + x;
        let y = dy + y;
        if x < 0 || x > 7 || y > 7 || y < 0 {
            return t;
        }
        match self.board[x as usize][y as usize] {
            Square::None => {
                t.push((x as usize, y as usize));
                if recurive {
                    let mut tt: Vec<(usize, usize)> = self.check_move(x, y, dx, dy, self_color, true);
                    t.append(&mut tt);
                }
                return t;
            }
            Square::Piece { name: _, bow } => {
                if self_color != bow {
                    t.push((x as usize, y as usize));
                };
            }
        }
        t
    }

    /// 判断点位 tx,ty 的dx,dy方向上是否没有 ennemy_color 的名称为 piece_name 之一的棋子
    fn check_for_safe(
        &self,
        tx: i8,
        ty: i8,
        dx: i8,
        dy: i8,
        piece_name: Vec<char>,
        enemy_color: bool,
        recursive: bool,
    ) -> bool {
        let tx = tx + dx;
        let ty = ty + dy;
        if tx < 0 || tx > 7 || ty < 0 || ty > 7 {
            return true;
        }
        if let Square::Piece { name, bow } = self.board[tx as usize][ty as usize] {
            if piece_name.contains(&name) && enemy_color == bow {
                return false;
            }
            return true;
        } else {
            if recursive {
                return self.check_for_safe(tx, ty, dx, dy, piece_name, enemy_color, recursive);
            } else {
                return true;
            }
        }
    }
}

const PIECE_K: char = '\u{2654}';
const PIECE_Q: char = '\u{2655}';
const PIECE_R: char = '\u{2656}';
const PIECE_B: char = '\u{2657}';
const PIECE_N: char = '\u{2658}';
const PIECE_P: char = '\u{2659}';
const PIECE_ORDER: [char; 8] = [
    PIECE_R, PIECE_N, PIECE_B, PIECE_K, PIECE_Q, PIECE_B, PIECE_N, PIECE_R,
];
