use std::collections::HashMap;

use serde::Serialize;
pub trait Choise{}
pub trait GameState {
    fn whose_turn() -> bool;
    fn eval()->u32;
    fn possible_choise()->Vec<Box<dyn Choise>>;
    fn take_choise(self:&Self,c:impl Choise)-> Self;
}
#[derive(Clone, Copy)]
#[derive(Serialize)]
#[serde(untagged)]
pub enum Square {
    None,
    Piece{name:char,bow:bool}
}


#[derive(Serialize)]
pub struct Board{
    board:[[Square;8];8],
    whose_turn: bool
}
pub struct ChessGame{
    step:Vec<Board>
}
impl ChessGame{
    pub fn to_view_map(&self) -> HashMap<String, Square> {
        if let Some(b) = self.step.last(){
            b.to_view_map()
        }else {
            panic!("没有")
        }
    }
    pub fn new()->Self{
        ChessGame{
            step:vec![Board::new()]
        }
    }
    pub fn move_p(&mut self,from_p:String,to_p:String) -> Result<HashMap<String, Square>,String>{
        if from_p.len()!=2 ||to_p.len()!=2{
           return  Err("不对".to_string());
        }
        let b = self.step.last().unwrap();
        let from_p = Self::parse_coor(from_p)?;
        let to_p = Self::parse_coor(to_p)?;
        let b = b.move_p(from_p,to_p);
        let t = b.to_view_map();
        self.step.push(b);
        return Ok(t);
    }
    pub fn parse_coor(h8:String)->Result<(usize,usize),String>{
        if h8.len()!=2{
            return Err("无法解析坐标".to_string());
        }
        let (x,y) = h8.split_at(1);
        let x = match x.chars().nth(0) {
            Some(c@'A'..='H') => {
                let t = c as usize - b'A' as usize;
                t
            }
            _ => return Err("坐标字母A-H".to_string())
        };
        let y = match y.parse::<usize>() {
            Ok(c@1..=8) => c-1,
            _ => return Err("坐标数字1-8".to_string()),
        };
        return Ok((x,y));
    }
}

impl Board {
    pub fn new()->Self{
        let mut board:[[Square;8];8] = [[Square::None;8];8];
        for i in 0..8{
            board[i][0] = Square::Piece{name:PIECE_ORDER[i], bow:false};
            board[i][1] = Square::Piece{name:PIECE_P, bow:false};
            board[i][6] = Square::Piece{name:PIECE_P, bow:true};
            board[i][7] = Square::Piece{name:PIECE_ORDER[i], bow:true};
        }
        Board{board,whose_turn:false}
    }
    
    pub fn to_view_map(&self)->HashMap<String,Square>{
        let mut map = HashMap::new();
        for i in 0..8{
            for j in 0..8{
                if let Square::Piece { name, bow } = self.board[i][j]{
                    let mut id = String::new();
                    id.push(('A' as u8 + i as u8)  as char);
                    id.push_str((j+1).to_string().as_str());
                    map.insert(id,Square::Piece { name, bow });
                }
            }
        }
        map
    }
    
    fn move_p(&self, from_p: (usize,usize), to_p: (usize,usize)) ->Self {
        let mut b = Board{
            board:self.board.clone(),
            whose_turn:!self.whose_turn
        };
        b.board[to_p.0][to_p.1] = b.board[from_p.0][from_p.1];
        b.board[from_p.0][from_p.1] = Square::None;
        return b;
    }
}

const PIECE_K:char = '\u{2654}';
const PIECE_Q:char = '\u{2655}';
const PIECE_R:char = '\u{2656}';
const PIECE_B:char = '\u{2657}';
const PIECE_N:char = '\u{2658}';
const PIECE_P:char = '\u{2659}';
const PIECE_ORDER: [char; 8] = [PIECE_R,PIECE_N,PIECE_B,PIECE_K,PIECE_Q,PIECE_B,PIECE_N,PIECE_R];