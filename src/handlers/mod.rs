use serde::Serialize;

pub mod game;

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
