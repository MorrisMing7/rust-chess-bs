use std::{
    fs::{self},
    sync::Arc,
};

use actix_web::{get, post, put, web, App, HttpRequest, HttpResponse, HttpServer, Responder, Result};

use chess_rust::chess_game::ChessGame;
use dashmap::DashMap;
use serde::Serialize;
async fn greet(req: HttpRequest) -> impl Responder {
    let name = req.match_info().get("name").unwrap_or("World");
    format!("Hello {}!", &name)
}
const CHESS_HTML: &str = include_str!("../static/chess.html");
async fn index() -> impl Responder {
    if cfg!(debug_assertions) {
        if let Ok(f) = fs::read_to_string(r"C:\document\myGitlab\chess-rust\static\chess.html") {
            HttpResponse::Ok().content_type("text/html").body(f)
        } else {
            panic!("chess.html not found")
        }
    } else {
        HttpResponse::Ok().content_type("text/html").body(CHESS_HTML)
    }
}
#[derive(Serialize)]
struct BaseResp<T> {
    data: Option<T>,
    code: String,
    msg: String,
}
impl<T> BaseResp<T> {
    fn new(t: T) -> Self {
        BaseResp { data: Some(t), code: "200".to_string(), msg: "".to_string() }
    }
    fn error(c: String, m: String) -> Self {
        BaseResp { data: None, code: c, msg: m }
    }
}
type ChessGames = Arc<DashMap<i32, ChessGame>>;
#[get("/game/{id}")]
async fn get_game_board_info(path: web::Path<i32>, board_data: web::Data<ChessGames>) -> Result<impl Responder> {
    let id = path.to_le();
    println!("get Game: {}", id);
    if let Some(board) = board_data.get(&id) {
        Ok(web::Json(BaseResp::new(board.value().to_view_map())))
    } else {
        board_data.insert(id, ChessGame::new());
        Ok(web::Json(BaseResp::new(ChessGame::new().to_view_map())))
    }
}
#[put("/game/avaibleMove/{id}/{xy}")]
async fn avaible_move(path_v: web::Path<(i32, String)>, board_data: web::Data<ChessGames>) -> impl Responder {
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

#[post("/game/move/{id}/{xy}/{xy2}")]
async fn move_piece(path_v: web::Path<(i32, String, String)>, board_data: web::Data<ChessGames>) -> impl Responder {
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

#[post("/game/pawnPromote/{id}/{name}")]
async fn piece_pawn_promote(path_v: web::Path<(i32, char)>, board_data: web::Data<ChessGames>) -> impl Responder {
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

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("app running 21211");
    let board_data: ChessGames = Arc::new(DashMap::new());
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(board_data.clone()))
            .route("/greet/{name}", web::get().to(greet))
            .route("/", web::get().to(index))
            .service(get_game_board_info)
            .service(move_piece)
            .service(avaible_move)
            .service(piece_pawn_promote)
    })
    .bind("127.0.0.1:21211")?
    .run()
    .await
}

#[cfg(test)]
mod test {
    #[test]
    fn testxxx() {
        let t = [[false; 2]; 2];
        let mut t2 = t;
        t2[0][1] = true;
        println!("{}", t[0][1]);
        println!("------------------")
    }
}
