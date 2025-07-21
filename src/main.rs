use std::{
    fs::{self},
    sync::Arc,
};

use actix_web::{web, App, HttpRequest, HttpResponse, HttpServer, Responder};

use chess_rust::chess_game::ChessGame;
use dashmap::DashMap;

mod handlers;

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

type ChessGames = Arc<DashMap<i32, ChessGame>>;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("haahahaha app running on port 21211");
    let board_data: ChessGames = Arc::new(DashMap::new());
    HttpServer::new(move || {
        App::new()
            .app_data(web::Data::new(board_data.clone()))
            .route("/greet/{name}", web::get().to(greet))
            .route("/", web::get().to(index))
            .route("/game/{id}", web::get().to(handlers::game::get_game_board_info))
            .route("/game/avaibleMove/{id}/{xy}", web::put().to(handlers::game::avaible_move))
            .route("/game/move/{id}/{xy}/{xy2}", web::post().to(handlers::game::move_piece))
            .route("/game/pawnPromote/{id}/{name}", web::post().to(handlers::game::piece_pawn_promote))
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
