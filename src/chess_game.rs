use std::collections::HashMap;

use crate::chess_board::{Board,Square};

pub trait Choise{}
pub trait GameState {
    fn whose_turn() -> bool;
    fn eval()->u32;
    fn possible_choise()->Vec<Box<dyn Choise>>;
    fn take_choise(self:&Self,c:impl Choise)-> Self;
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
