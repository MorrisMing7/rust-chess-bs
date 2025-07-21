use actix_web::{web, Responder, Result};

use chess_rust::chess_game::ChessGame;

use crate::{handlers::BaseResp, ChessGames};

pub async fn get_game_board_info(path: web::Path<i32>, board_data: web::Data<ChessGames>) -> Result<impl Responder> {
    let id = path.to_le();
    println!("get Game: {}", id);
    if let Some(board) = board_data.get(&id) {
        Ok(web::Json(BaseResp::new(board.value().to_view_map())))
    } else {
        board_data.insert(id, ChessGame::new());
        Ok(web::Json(BaseResp::new(ChessGame::new().to_view_map())))
    }
}

pub async fn avaible_move(path_v: web::Path<(i32, String)>, board_data: web::Data<ChessGames>) -> impl Responder {
    let (id, from_p) = path_v.into_inner();
    println!("Game move: {}", id);
    if let Some(board) = board_data.get(&id) {
        match board.find_piece_avaible_move(from_p) {
            Ok(t) => return web::Json(BaseResp::new(t)),
            Err(e) => return web::Json(BaseResp::error("400".to_string(), e)),
        };
    } else {
        board_data.insert(id, ChessGame::new());
        return web::Json(BaseResp::error("400".to_string(), "无此对局".to_string()));
    }
}

pub async fn move_piece(path_v: web::Path<(i32, String, String)>, board_data: web::Data<ChessGames>) -> impl Responder {
    let (id, from_p, to_p) = path_v.into_inner();
    println!("Game move: {}", id);
    if let Some(mut board) = board_data.get_mut(&id) {
        match board.value_mut().move_p(from_p, to_p) {
            Ok(t) => return web::Json(BaseResp::new(t)),
            Err(e) => return web::Json(BaseResp::error("400".to_string(), e)),
        };
    } else {
        return web::Json(BaseResp::error("400".to_string(), "无此对局".to_string()));
    }
}

pub async fn piece_pawn_promote(path_v: web::Path<(i32, char)>, board_data: web::Data<ChessGames>) -> impl Responder {
    let (id, name) = path_v.into_inner();
    println!("Game move: {}", id);
    if let Some(mut board) = board_data.get_mut(&id) {
        match board.value_mut().pawn_promote(name) {
            Ok(t) => return web::Json(BaseResp::new(t)),
            Err(_) => todo!(),
        };
    } else {
        return web::Json(BaseResp::error("400".to_string(), "无此对局".to_string()));
    }
}
