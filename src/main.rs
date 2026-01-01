use tokio::{
    spawn,
    time::{Duration, sleep},
};

async fn say_hello() {
    sleep(Duration::from_millis(1000)).await;
    println!("hello");
}
async fn say_world() {
    sleep(Duration::from_millis(1000)).await;
    println!("world");
}
#[tokio::main]
async fn main() {
    spawn(say_hello());
    spawn(say_world());
    sleep(Duration::from_millis(1000)).await;
}
