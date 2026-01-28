use std::sync::OnceLock;

use salvo::prelude::*;
use sqlx::{FromRow, PgPool};
use serde::Serialize;

static PG_POOL: OnceLock<PgPool> = OnceLock::new();

#[inline]
pub fn get_pgpool() -> &'static PgPool {
    PG_POOL.get().unwrap()
}

#[derive(FromRow, Serialize, Debug)]
pub struct User {
    pub id: i64,
    pub username: String,
    pub password: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt().init();

    dotenvy::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL").unwrap();
    let pool = PgPool::connect(&db_url).await.unwrap();
    PG_POOL.set(pool).unwrap();

    let router = Router::with_path("users").get(get_user);
    let acceptor = TcpListener::new("0.0.0.0:8089").bind().await;

    Server::new(acceptor).serve(router).await;
}

#[handler]
pub async fn get_user(req: &mut Request, res: &mut Response) {
    let uid = req.query::<i64>("uid").unwrap();
//    let data = sqlx::query_as::<_, User>("select * from users where id = $1")
//	.bind(uid)
//	.fetch_one(get_pgpool())
//	.await
//	.unwrap();

    let data = sqlx::query_as!(
	User,
	"select id,username,password from users where id = $1",
	uid
    ).fetch_one(get_pgpool()).await.unwrap();

    res.render(serde_json::to_string(&data).unwrap());
}
