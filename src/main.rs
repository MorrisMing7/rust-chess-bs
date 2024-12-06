use std::fs::{self, File};

use actix_web::{get, web, App, HttpRequest, HttpResponse, HttpServer, Responder, Result};
use chess_rust::Board;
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
        HttpResponse::Ok()
            .content_type("text/html")
            .body(CHESS_HTML)
    }
}
#[derive(Serialize)]
struct BaseResp<'a, T: 'a> {
    data: T,
    code: &'a str,
    msg: &'a str,
}
impl<'a, T> BaseResp<'a, T> {
    fn new(t: T) -> Self {
        BaseResp {
            data: t,
            code: "200",
            msg: "",
        }
    }
}
#[get("/game/{id}")]
async fn get_game_board_info(path: web::Path<i32>) -> Result<impl Responder> {
    let id = path.to_le();
    println!("get Game: {}", id);
    Ok(web::Json(BaseResp::new(Board::new().to_view_map())))
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .route("/greet/{name}", web::get().to(greet))
            .route("/", web::get().to(index))
            .service(get_game_board_info)
    })
    .bind("127.0.0.1:21211")?
    .run()
    .await
}
